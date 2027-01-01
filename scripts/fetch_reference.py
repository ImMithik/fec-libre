#!/usr/bin/env python3
"""Retrieve and verify the historical reference without altering an existing copy."""
from pathlib import Path
import subprocess
ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'upstream-test-compta-demat'
REV = '1563a42a260e754a7543b2ee178d4300d1582db5'
TREE = 'b260b763296ea7d04d3a4a9ff5f1247004c46bbd'
if not DEST.exists():
    subprocess.run(['git', 'clone', 'https://github.com/vcabaret/Test-Compta-Demat.git', str(DEST)], check=True)
    subprocess.run(['git', '-C', str(DEST), 'checkout', '--detach', REV], check=True)
for expression, expected in [('HEAD', REV), ('HEAD^{tree}', TREE)]:
    actual = subprocess.check_output(['git', '-C', str(DEST), 'rev-parse', expression], text=True).strip()
    if actual != expected:
        raise SystemExit('Existing reference differs; left untouched. Expected ' + expected)
if subprocess.check_output(['git', '-C', str(DEST), 'diff', 'HEAD', '--'], text=True):
    raise SystemExit('Reference contains modified tracked files; left untouched.')
print('Historical revision and tree verified.')
