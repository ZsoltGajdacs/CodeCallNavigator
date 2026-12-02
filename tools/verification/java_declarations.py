"""Recognize a small Java declaration grammar with no authored executable bodies."""

import re


IDENTIFIER = r'[A-Za-z_][A-Za-z_0-9]*'
NAME = rf'{IDENTIFIER}(?:\s*\.\s*{IDENTIFIER})*'
ANNOTATION_VALUE = rf'(?:{NAME}|"")'
ANNOTATION_PAIR = rf'{IDENTIFIER}\s*=\s*{ANNOTATION_VALUE}'
ANNOTATION_ARGUMENTS = rf'(?:{ANNOTATION_VALUE}|{ANNOTATION_PAIR}(?:\s*,\s*{ANNOTATION_PAIR})*)'
ANNOTATION = rf'@{NAME}(?:\s*\(\s*{ANNOTATION_ARGUMENTS}\s*\))?\s*'
ANNOTATIONS = rf'(?:{ANNOTATION})*'
ARRAY = r'(?:\s*\[\s*\])*'
SIMPLE_TYPE = rf'{NAME}{ARRAY}'


def generic_type(argument):
    return rf'{NAME}(?:\s*<\s*{argument}(?:\s*,\s*{argument})*\s*>)?{ARRAY}'


TYPE = generic_type(generic_type(SIMPLE_TYPE))
PARAMETER = rf'{ANNOTATIONS}{TYPE}\s+{IDENTIFIER}'
PARAMETERS = rf'(?:{PARAMETER}(?:\s*,\s*{PARAMETER})*)?'
METHOD = rf'{ANNOTATIONS}(?:public\s+)?(?:abstract\s+)?{TYPE}\s+{IDENTIFIER}\s*\(\s*{PARAMETERS}\s*\)\s*;'
INTERFACE = (
    rf'{ANNOTATIONS}(?:public\s+)?@?interface\s+{IDENTIFIER}\s*'
    rf'{{(?:\s*(?:{METHOD}|;))*\s*}}'
)
FIELD = rf'{ANNOTATIONS}(?:(?:public|protected|private|static|final|transient|volatile)\s+)*{TYPE}\s+{IDENTIFIER}\s*;'
FIELD_CLASS = rf'{ANNOTATIONS}(?:public\s+)?(?:final\s+)?class\s+{IDENTIFIER}\s*{{(?:\s*{FIELD})+\s*}}'
RECORD = rf'{ANNOTATIONS}(?:public\s+)?record\s+{IDENTIFIER}\s*\(\s*{PARAMETERS}\s*\)\s*{{\s*}}'
DECLARATION = re.compile(rf'(?:{INTERFACE}|{FIELD_CLASS}|{RECORD})')
HEADER = rf'(?:package\s+{NAME}\s*;\s*)?(?:import\s+{NAME}\s*;\s*)*'
LEXEME = re.compile(r'//[^\r\n]*|/\*[\s\S]*?\*/|"(?:\\[^\r\n]|[^"\\\r\n])*"')


def java_declarations_only(source):
    # Unicode escapes can change Java tokens before parsing. Leave those and
    # any unsupported constructs subject to the normal numeric-score check.
    if r'\u' in source:
        return False
    source = LEXEME.sub(lambda match: '""' if match[0].startswith('"') else ' ', source)
    source, count = DECLARATION.subn(';', source)
    if not count:
        return False
    while count:
        source, count = DECLARATION.subn(';', source)
    return re.fullmatch(rf'\s*{HEADER}(?:;\s*)+', source) is not None
