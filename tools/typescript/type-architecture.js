'use strict';
const {declarationName}=require('./type-declaration-identity.js');
const {methodArchitecture}=require('./method-architecture.js');

function collectReferences(context,checker,owner,typeKinds) {
  const {ts}=context;
  const references=new Set();
  function visit(node) {
    if(node!==owner && typeKinds.has(node.kind)) return;
    if(ts.isTypeReferenceNode(node)||ts.isExpressionWithTypeArguments(node)) {
      const target=declarationName(context,checker,node.typeName||node.expression);
      if(target) references.add(target);
    }
    ts.forEachChild(node,visit);
  }
  visit(owner);
  return references;
}
function collectImplementations(context,checker,owner) {
  const clauses=owner.heritageClauses||[];
  return new Set(clauses.filter(clause=>clause.token===context.ts.SyntaxKind.ImplementsKeyword)
    .flatMap(clause=>clause.types.map(type=>declarationName(context,checker,type.expression,true))).filter(Boolean));
}
/** Capture declaration identity, exposure, and compiler-owned dependencies. */
function typeDeclarations(context,checker,file,operationIdentity) {
  const {ClassDeclaration,ClassExpression,InterfaceDeclaration,EnumDeclaration,TypeAliasDeclaration}=context.ts.SyntaxKind;
  const typeKinds=new Set([ClassDeclaration,ClassExpression,InterfaceDeclaration,EnumDeclaration,TypeAliasDeclaration]);
  const types=new Map();
  const exported=exportedSymbols(context.ts,checker,file);
  const inventory={context,checker,typeKinds,types,exported,operationIdentity};
  function visit(node) {
    if(typeKinds.has(node.kind) && node.name) collectType(inventory,node);
    context.ts.forEachChild(node,visit);
  }
  visit(file);
  return [...types.keys()].sort().map(name=>{
    const type=types.get(name);
    return {name,implemented_types:[...type.implemented].sort(),
      referenced_types:[...type.referenced].filter(target=>target!==name).sort(),
      kind:type.kind,exported:type.exported,methods:type.methods};
  });
}

function collectType(inventory,node) {
  const {context,checker,typeKinds,types,exported,operationIdentity}=inventory;
  const name=declarationName(context,checker,node.name);
  if(!name) return;
  const type=types.get(name)||{
    implemented:new Set(),referenced:new Set(),methods:[],
    kind:declarationKind(context.ts,node),exported:exported?.has(checker.getSymbolAtLocation(node.name))
  };
  for(const target of collectImplementations(context,checker,node)) type.implemented.add(target);
  for(const target of collectReferences(context,checker,node,typeKinds)) type.referenced.add(target);
  type.methods.push(...collectMethods(context,checker,node,operationIdentity));
  types.set(name,type);
}

function collectMethods(context,checker,node,operationIdentity) {
  const methods=[];
  for(const member of node.members||[]) {
    if(!isOperation(context.ts,member)) continue;
    const method=methodArchitecture(context,checker,member,operationIdentity);
    if(method) methods.push(method);
  }
  return methods;
}

function isOperation(ts,node) {
  return ts.isMethodDeclaration(node)||ts.isMethodSignature(node)||ts.isConstructorDeclaration(node);
}

function declarationKind(ts,node) {
  if(ts.isInterfaceDeclaration(node)) return 'interface';
  return ts.isClassLike(node) ? 'class' : 'other';
}

function exportedSymbols(ts,checker,file) {
  const symbol=checker.getSymbolAtLocation(file);
  if(!symbol) return undefined;
  return new Set(checker.getExportsOfModule(symbol).map(member=>
    member.flags&ts.SymbolFlags.Alias ? checker.getAliasedSymbol(member) : member));
}
module.exports={typeDeclarations};
