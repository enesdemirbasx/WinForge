"""Lists `t!`/`tf!` calls that have no arm for a language.

    python -X utf8 scripts/i18n-scan.py           counts the missing arms of every language
    python -X utf8 scripts/i18n-scan.py tr        prints each call without a `tr:` arm (file:line: English text)

Exit code is 0 either way; this is an audit tool, not a gate (a language without an arm shows the English text).
"""
from pathlib import Path
import collections
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
STRING = r'"(?:[^"\\]|\\.)*"'
CALL = re.compile(r'\btf?!\s*\(\s*(' + STRING + r')\s*,\s*(' + STRING + r')((?:[^()]|\([^()]*\))*)\)', re.S)
ARM = re.compile(r'(\w+)\s*:\s*' + STRING)
LANGS = ['ar', 'ja', 'pt', 'zh', 'cs', 'es', 'de', 'fr', 'tr', 'tw', 'ko', 'uk', 'pl']


def sources():
    for base in ('plugins', 'common/src', 'src'):
        for p in sorted((ROOT / base).rglob('*.rs')):
            if 'target' not in p.parts:
                yield p


def calls():
    for p in sources():
        src = p.read_text(encoding='utf-8', errors='ignore')
        for m in CALL.finditer(src):
            line = src.count('\n', 0, m.start()) + 1
            yield p.relative_to(ROOT).as_posix(), line, m.group(2), set(ARM.findall(m.group(3)))


def main():
    want = sys.argv[1] if len(sys.argv) > 1 else None
    if want:
        rows = [f'{f}:{line}: {en}' for f, line, en, have in calls() if want not in have]
        print(len(rows))
        print('\n'.join(rows))
        return
    total = full = 0
    miss = collections.Counter()
    for _, _, _, have in calls():
        total += 1
        lacks = [l for l in LANGS if l not in have]
        if not lacks:
            full += 1
        for l in lacks:
            miss[l] += 1
    print(f'calls {total}, complete {full}')
    for l, n in miss.most_common():
        print(f'{l}: {n}')


if __name__ == '__main__':
    main()
