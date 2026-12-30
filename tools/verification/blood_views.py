"""Static guards for the Blood desktop presentation boundary."""
import re

# Blood has line comments, raw strings and ${...} expressions in ordinary strings.
_CODE = re.compile(r"""//[^\n]*|'(?:\\.|[^'\\])*'|\br(#*)".*?"\1|["{}]""", re.DOTALL)
_QUOTED = re.compile(r'\\.|\$\$|\$\{|"')


def _string(text, start, output):
    while match := _QUOTED.search(text, start):
        start = match.end()
        if match[0] == '"':
            return start
        if match[0] == '${':
            start = _code(text, start, output, 1)
    return len(text)


def _code(text, start, output, depth):
    while match := _CODE.search(text, start):
        output.append(text[start:match.start()])
        start = match.end()
        token = match[0]
        if token == '"':
            output.append(' " ')
            start = _string(text, start, output)
        elif token in ('{', '}'):
            depth += 1 if token == '{' else -1
            if depth == 0:
                return start
            output.append(token)
        else:
            output.append(' ')
    output.append(text[start:])
    return len(text)


def code_only(text):
    """Keep code inside interpolation and discard string data and comments."""
    output = []
    _code(text, 0, output, 1)
    return ''.join(output)


_NATIVE = re.compile(
    r'\b(?:(?:ui|gpu|objc|appkit|metal|cocoa)\s*\.|AppKit|Metal|Cocoa|'
    r'NS(?:Window|View|Application)\w*|MTL[A-Z]\w*|std\.ffi|'
    r'(?:Native|Window|Texture|View|Surface)Handle|(?:native|window|texture|view|surface)_handle)\b')
_ACCESS = re.compile(
    r'\b(?:std\.(?:os|ffi|fs_ops|ReadMap|db|sys\.(?:Process|Fs|SystemFs|FsSys|Env|Stdio|Host|Db|Child|ProcSys|spawn\w*|command|write_text|exec_replace|run_batch))|'
    r'b?sqlite\w*|storage|extern\s+service)\b', re.IGNORECASE)
_DECLARATION = re.compile(
    r'\b(?:(priv|pub)\s+)?(?:linear\s+)?(fn|type|struct|enum|trait|service|const|test|namespace)\b')
_EFFECTS = re.compile(r'\b(?:needs|fails|from)\s*\{([^{}]*)\}')


_HOST_TYPE = re.compile(r'\b(?:ccn_core|std\.(?:os|ReadMap|sys\.(?:Child|Process|Fs|Host|ProcSys)))\b')


def _check_exports(source):
    # Blood exports bare declarations too. Check function signatures
    # (including failure and service types), leaving implementation calls free.
    declarations = list(_DECLARATION.finditer(source))
    for index, declaration in enumerate(declarations):
        visibility, kind = declaration.groups()
        if visibility == 'priv' or kind in ('test', 'namespace'):
            continue
        end = declarations[index + 1].start() if index + 1 < len(declarations) else len(source)
        signature = source[declaration.end():end]
        if kind == 'fn':
            # Only the standalone command entry point owns filesystem effects.
            if ' '.join(signature.split()).startswith(
                    'main() -> u8 needs { std.sys.Stdio, std.sys.Env, std.sys.Fs } {'):
                continue
            signature = _EFFECTS.sub(r' \1 ', signature).partition('{')[0]
        if _HOST_TYPE.search(signature):
            raise ValueError('Desktop public interfaces cannot expose core or host types')


def check_view_source(member, text):
    source = re.sub(r'\s*\.\s*', '.', code_only(text))
    if member in ('desktop', 'core') and _NATIVE.search(source):
        raise ValueError(f'{member} cannot depend on native handles or UI toolkits')
    if member == 'ui' and _ACCESS.search(source):
        raise ValueError('UI cannot access processes, storage or foreign functions')
    if member == 'desktop':
        _check_exports(source)
