'use strict';
const path=require('node:path');
const {sourcePath}=require('./paths.js');

/** Keep compiler declarations addressable without persisting checkout paths. */
function declarationName(context,checker,node,interfacesOnly=false) {
  const symbol=resolvedSymbol(context,checker,node);
  return declarationNameForSymbol(context,checker,symbol,interfacesOnly);
}
function declarationNameForSymbol(context,checker,symbol,interfacesOnly=false) {
  if(!symbol) return undefined;
  const declarations=symbol.declarations||[];
  if(interfacesOnly && !declarations.every(context.ts.isInterfaceDeclaration)) return undefined;
  const source=ownedDeclarationFile(context,declarations);
  if(!source) return undefined;
  const name=checker.getFullyQualifiedName(symbol).replace(/^"[^"]+"\./,'');
  return JSON.stringify([path.relative(path.dirname(context.config),source),name]);
}
function resolvedSymbol(context,checker,node) {
  const symbol=checker.getSymbolAtLocation(node);
  return symbol?.flags&context.ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
}
function ownedDeclarationFile(context,declarations) {
  const files=new Set(declarations.map(item=>sourcePath(item.getSourceFile())));
  if(files.size!==1) return undefined;
  const [source]=files;
  return context.owners.has(source) ? source : undefined;
}
module.exports={declarationName,declarationNameForSymbol};
