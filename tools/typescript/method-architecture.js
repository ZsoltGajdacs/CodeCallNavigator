'use strict';
const {declarationName,declarationNameForSymbol}=require('./type-declaration-identity.js');

class OperationDependencies {
  constructor(context,checker,operationIdentity) {
    this.context=context;
    this.checker=checker;
    this.ts=context.ts;
    this.operationIdentity=operationIdentity;
    this.referenced=new Set();
    this.calledTypes=new Set();
    this.calledSymbols=new Set();
  }

  collect(declaration) {
    const visit=node=>{
      if(node!==declaration && this.separateOperation(node)) return;
      this.reference(node);
      this.call(node);
      this.ts.forEachChild(node,visit);
    };
    visit(declaration);
  }

  separateOperation(node) {
    return this.ts.isFunctionLike(node)||this.ts.isClassLike(node);
  }

  reference(node) {
    if(!this.ts.isTypeReferenceNode(node)&&!this.ts.isExpressionWithTypeArguments(node)) return;
    const target=declarationName(this.context,this.checker,node.typeName||node.expression);
    if(target) this.referenced.add(target);
  }

  call(node) {
    if(!this.ts.isCallExpression(node)&&!this.ts.isNewExpression(node)) return;
    const target=this.checker.getResolvedSignature(node)?.declaration;
    if(target) this.addDeclaredTarget(target);
  }

  addDeclaredTarget(target) {
    const owner=operationOwner(this.ts,target);
    const type=owner?.name && declarationName(this.context,this.checker,owner.name);
    const symbol=this.operationIdentity(target);
    if(type) this.calledTypes.add(type);
    if(symbol) this.calledSymbols.add(symbol);
  }

  facts() {
    return {
      referenced_types:[...this.referenced].sort(),
      called_types:[...this.calledTypes].sort(),
      called_symbols:[...this.calledSymbols].sort()
    };
  }
}

function methodArchitecture(context,checker,declaration,operationIdentity) {
  const signature=checker.getSignatureFromDeclaration(declaration);
  const name=context.ts.isConstructorDeclaration(declaration) ? 'constructor' : declaration.name?.getText();
  if(!signature || !name) return undefined;
  const dependencies=new OperationDependencies(context,checker,operationIdentity);
  dependencies.collect(declaration);
  return {
    name,
    symbol:operationIdentity(declaration),
    parameter_types:declaration.parameters.map(parameter=>typeName(context,checker,checker.getTypeAtLocation(parameter))).filter(Boolean),
    return_type:typeName(context,checker,checker.getReturnTypeOfSignature(signature)),
    ...dependencies.facts()
  };
}

function operationOwner(ts,declaration) {
  if(ts.isClassLike(declaration)) return declaration;
  const owner=declaration.parent;
  return owner && (ts.isClassLike(owner)||ts.isInterfaceDeclaration(owner)) ? owner : undefined;
}

function typeName(context,checker,type) {
  return declarationNameForSymbol(context,checker,type.aliasSymbol||type.getSymbol());
}

module.exports={methodArchitecture};
