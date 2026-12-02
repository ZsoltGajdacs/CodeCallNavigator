'use strict';
const path = require('node:path');

const EXAMPLES_PER_GROUP = 3;
const MAX_EXAMPLE_CHARACTERS = 240;

class CompilerDiagnostics extends Error {
  constructor(ts, errors, dependencyFiles) {
    super(ts.formatDiagnostics(errors, {
      getCanonicalFileName: file => file,
      getCurrentDirectory: () => process.cwd(),
      getNewLine: () => '\n',
    }));
    this.typescript = summarize(ts, errors, dependencyFiles);
  }
}

function groupFor(file, dependencyFiles) {
  if (!file) return 'unlocated';
  if (dependencyFiles?.has(file) || file.fileName.split(path.sep).includes('node_modules')) {
    return 'dependency';
  }
  return 'project';
}

function location({file, start}) {
  if (!file) return {};
  const filePath = path.resolve(file.fileName);
  if (start === undefined) return {path: filePath};
  const {line, character} = file.getLineAndCharacterOfPosition(start);
  return {path: filePath, line: line + 1, column: character + 1};
}

function shortMessage(ts, diagnostic) {
  const message = ts.flattenDiagnosticMessageText(diagnostic.messageText, ' ').replace(/\s+/gu, ' ').trim();
  const characters = Array.from(message);
  if (characters.length <= MAX_EXAMPLE_CHARACTERS) return message;
  return characters.slice(0, MAX_EXAMPLE_CHARACTERS - 1).join('') + '…';
}

function summarize(ts, errors, dependencyFiles) {
  const counts = {project: 0, dependency: 0, unlocated: 0};
  const examples = [];
  for (const diagnostic of errors) {
    const group = groupFor(diagnostic.file, dependencyFiles);
    counts[group]++;
    if (counts[group] <= EXAMPLES_PER_GROUP) {
      examples.push({group, ...location(diagnostic), code: diagnostic.code, message: shortMessage(ts, diagnostic)});
    }
  }
  return {compiler_version: ts.version, counts, examples};
}

function failDiagnostics(ts, diagnostics, dependencyFiles) {
  const errors = diagnostics.filter(diagnostic => diagnostic.category === ts.DiagnosticCategory.Error);
  if (errors.length) throw new CompilerDiagnostics(ts, errors, dependencyFiles);
}

module.exports = {CompilerDiagnostics, failDiagnostics};
