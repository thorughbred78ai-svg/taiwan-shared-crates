#!/usr/bin/env python3
"""hh-spec migration: copy missing spec files from template. Dry-run by default;
--apply to write. Never overwrites existing files. Usage: migrate_spec.py REPO [--apply]"""
import os,sys,shutil
tpl=os.path.expanduser('~/projects/taiwan-rust-service-template')
repo=os.path.abspath(sys.argv[1]); apply='--apply' in sys.argv
files=['scripts/check_unified_spec.py','scripts/deploy_check.py','scripts/check_pii.py','docs/PERSONAL-DATA-PROTECTION.md','docs/ARCHITECTURE-C4.md','docs/MODEL-BENCHMARK.md','.github/workflows/spec-check.yml']
for f in files:
 dst=os.path.join(repo,f)
 if os.path.exists(dst): print('keep   ',f)
 else:
  print(('copy   ' if apply else 'would copy '),f)
  if apply: os.makedirs(os.path.dirname(dst),exist_ok=True); shutil.copy(os.path.join(tpl,f),dst)
print('dry-run only; add --apply to write' if not apply else 'applied (no overwrites)')
