#!/usr/bin/env python3
"""Golden-data validation against international public spec structures.
Fixtures are synthetic values shaped by RFC 7946 GeoJSON, STAC 1.0,
OGC API Features and OGC SensorThings; no third-party data is copied.
Usage: validate_golden.py [--url http://127.0.0.1:8937/stac ...]
Exit 0 pass, 1 fail. cannot_judge is a valid explicit state, never safe.
"""
import json,sys,urllib.request,os
root=os.path.join(os.path.dirname(__file__),'..','fixtures','golden')
def check(name,obj):
    errs=[]
    if 'geojson' in name or 'ogc' in name:
        if obj.get('type')!='FeatureCollection': errs.append('type')
        for f in obj.get('features',[]):
            c=(f.get('geometry') or {}).get('coordinates')
            if c and not (-180<=c[0]<=180 and -90<=c[1]<=90): errs.append('coord range')
    if 'stac' in name:
        if obj.get('stac_version')!='1.0.0': errs.append('stac_version')
        if not obj.get('license'): errs.append('license missing')
    if 'sensorthings' in name:
        if 'phenomenonTime' not in obj: errs.append('time')
        if obj.get('result') is None and obj.get('resultQuality')!='cannot_judge': errs.append('null must be cannot_judge')
    return errs
fails=0
for n in sorted(os.listdir(root)):
    e=check(n,json.load(open(os.path.join(root,n))))
    print(('PASS' if not e else 'FAIL'),n,e); fails+=bool(e)
args=sys.argv[1:]
while '--url' in args:
    i=args.index('--url'); url=args[i+1]; del args[i:i+2]
    try:
        with urllib.request.urlopen(url,timeout=5) as r: obj=json.load(r)
        e=[]
        if isinstance(obj,dict) and obj.get('type') in ('Collection','Catalog') and not obj.get('stac_version'): e.append('stac_version')
        print(('PASS' if not e else 'FAIL'),url,e); fails+=bool(e)
    except Exception as ex:
        print('FAIL',url,type(ex).__name__); fails+=1
sys.exit(1 if fails else 0)
