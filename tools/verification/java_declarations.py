"""Recognize a small Java interface grammar with no executable bodies."""

import re


IDENTIFIER = r'[A-Za-z_][A-Za-z_0-9]*'
NAME = rf'{IDENTIFIER}(?:\s*\.\s*{IDENTIFIER})*'
ANNOTATION_VALUE = rf'(?:{NAME}|"")'
ANNOTATION = rf'@{NAME}(?:\s*\(\s*{ANNOTATION_VALUE}\s*\))?\s*'
ANNOTATIONS = rf'(?:{ANNOTATION})*'
TYPE = rf'{NAME}(?:\s*\[\s*\])*'
PARAMETER = rf'{ANNOTATIONS}{TYPE}\s+{IDENTIFIER}'
PARAMETERS = rf'(?:{PARAMETER}(?:\s*,\s*{PARAMETER})*)?'
METHOD = rf'{ANNOTATIONS}(?:public\s+)?(?:abstract\s+)?{TYPE}\s+{IDENTIFIER}\s*\(\s*{PARAMETERS}\s*\)\s*;'
INTERFACE = re.compile(
    rf'{ANNOTATIONS}(?:public\s+)?@?interface\s+{IDENTIFIER}\s*'
    rf'{{(?:\s*(?:{METHOD}|;))*\s*}}'
)
HEADER = rf'(?:package\s+{NAME}\s*;\s*)?(?:import\s+{NAME}\s*;\s*)*'
LEXEME = re.compile(r'//[^\r\n]*|/\*[\s\S]*?\*/|"(?:\\[^\r\n]|[^"\\\r\n])*"')


def java_interfaces_only(source):
    # Unicode escapes can change Java tokens before parsing. Leave those and
    # any unsupported constructs subject to the normal numeric-score check.
    if r'\u' in source:
        return False
    source = LEXEME.sub(lambda match: '""' if match[0].startswith('"') else ' ', source)
    source, count = INTERFACE.subn(';', source)
    if not count:
        return False
    while count:
        source, count = INTERFACE.subn(';', source)
    return re.fullmatch(rf'\s*{HEADER}(?:;\s*)+', source) is not None
