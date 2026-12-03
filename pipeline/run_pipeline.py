#!/usr/bin/env python3
"""Run a JSON-defined pipeline of local-llm scripts sequentially."""
import argparse, json, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PY = ROOT / 'ComfyUI_windows_portable' / 'python_embeded' / 'python.exe'


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--pipeline', required=True, help='pipeline JSON file')
    ap.add_argument('--out', default='', help='output/report folder')
    ap.add_argument('--continue-on-error', action='store_true')
    args = ap.parse_args()

    p = Path(args.pipeline)
    if not p.exists():
        print(f'pipeline not found: {p}', file=sys.stderr)
        return 2
    spec = json.loads(p.read_text(encoding='utf-8'))
    steps = spec.get('steps', [])
    if not isinstance(steps, list) or not steps:
        print('pipeline has no steps', file=sys.stderr)
        return 2
    out_dir = Path(args.out) if args.out else ROOT / 'pipeline' / 'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    py = str(PY if PY.exists() else sys.executable)
    report = {'pipeline': str(p), 'name': spec.get('name','pipeline'), 'started_at': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), 'steps': [], 'ok': True}

    for i, step in enumerate(steps, start=1):
        title = step.get('title') or step.get('name') or f'step-{i}'
        script = step.get('script')
        sargs = step.get('args', [])
        if not script:
            report['steps'].append({'title':title,'ok':False,'error':'missing script'})
            report['ok']=False
            if not args.continue_on_error: break
            continue
        script_path = (ROOT / script).resolve()
        cmd = [py, '-s', str(script_path)] + [str(a) for a in sargs]
        print(f'[pipeline] {i}/{len(steps)} {title}: {script}')
        t0=time.time()
        r = subprocess.run(cmd, cwd=str(ROOT), capture_output=True, text=True)
        dur=time.time()-t0
        ok = r.returncode == 0
        log_path = out_dir / f'step_{i:02d}_{re_sub(title)}.log'
        log_path.write_text((r.stdout or '') + ('\n--- STDERR ---\n' if r.stderr else '') + (r.stderr or ''), encoding='utf-8', errors='replace')
        report['steps'].append({'title':title,'script':script,'args':sargs,'ok':ok,'code':r.returncode,'seconds':round(dur,2),'log':str(log_path)})
        if not ok:
            report['ok']=False
            print(f'[pipeline] FAILED {title} (exit {r.returncode})')
            if not args.continue_on_error:
                break
        else:
            print(f'[pipeline] ok {title} ({dur:.1f}s)')
    report['finished_at']=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())
    rp = out_dir / 'pipeline_report.json'
    rp.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding='utf-8')
    print(f'[pipeline] report {rp}')
    return 0 if report['ok'] else 1


def re_sub(s):
    import re
    return re.sub(r'[^A-Za-z0-9_-]+','_',s).strip('_')[:40] or 'step'

if __name__ == '__main__':
    sys.exit(main())
