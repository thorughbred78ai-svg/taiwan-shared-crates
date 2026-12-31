#!/usr/bin/env python3
"""Validate a tw-source-catalog/1 JSON file (hh-spec-v4). Stdlib only.
Usage: check_source_catalog.py <catalog.json> [--strict]
Exit 0 = pass, 1 = fail. cannot_judge is a valid explicit state, never
treated as safe/good; missing fields are FAIL, not silently defaulted.
"""
import json, sys
REQ=["id","publisher","licence","coverage","evidence","freshness","key_required","cannot_judge_when"]
EVIDENCE={"observed","satellite","model","registry","statistics","mixed","cannot_judge"}
def main():
    if len(sys.argv)<2: print("usage: check_source_catalog.py <catalog.json>"); return 2
    try: data=json.load(open(sys.argv[1],encoding="utf-8"))
    except Exception as e: print(f"FAIL cannot read/parse: {e}"); return 1
    sources=data.get("sources") if isinstance(data,dict) else data
    if not isinstance(sources,list) or not sources:
        print("FAIL sources must be a non-empty list"); return 1
    fails=0; seen=set()
    for i,s in enumerate(sources):
        if not isinstance(s,dict): print(f"FAIL [{i}] not an object"); fails+=1; continue
        for f in REQ:
            if f not in s or s[f] in (None,"",[]):
                print(f"FAIL [{i}] {s.get('id','?')} missing {f}"); fails+=1
        if s.get("evidence") not in EVIDENCE:
            print(f"FAIL [{i}] {s.get('id','?')} evidence not in {sorted(EVIDENCE)}"); fails+=1
        if not isinstance(s.get("key_required"),bool):
            print(f"FAIL [{i}] {s.get('id','?')} key_required must be bool"); fails+=1
        if s.get("id") in seen:
            print(f"FAIL duplicate id {s.get('id')}"); fails+=1
        seen.add(s.get("id"))
    print(f"{'FAIL' if fails else 'PASS'} {len(sources)} sources, {fails} fails")
    return 1 if fails else 0
if __name__=="__main__": sys.exit(main())
