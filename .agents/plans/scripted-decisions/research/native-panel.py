#!/usr/bin/env python3
"""Invoke the skill panel.py with native Grok transport requested by the operator.
Usage: python3 native-panel.py SKILL_PANEL_PATH <panel.py arguments>
Only native Grok preflight/command and portable artifact metadata differ.
"""
import importlib.util, sys, json, re
from pathlib import Path
helper=Path(sys.argv.pop(1)).resolve()
spec=importlib.util.spec_from_file_location("skill_panel", helper)
p=importlib.util.module_from_spec(spec); spec.loader.exec_module(p)
original_binary, original_preflight, original_command=p.binary,p.preflight,p.command
p.DEFAULTS['grok']='grok-4.7'
p.EXCLUDE.update({'XAI_API_KEY','GROK_API_KEY','XAI_BASE_URL','GROK_BASE_URL','GROK_WS_URL','GROK_WS_ORIGIN','CLI_CHAT_PROXY_BASE_URL'})
def binary(seat):
    if seat!='grok': return original_binary(seat)
    cli=p.shutil.which('grok')
    if not cli: raise ValueError('Native grok CLI missing')
    return cli
p.binary=binary
def preflight(seat,model,cwd,env):
    if seat!='grok': return original_preflight(seat,model,cwd,env)
    p.valid_model(seat,model); cli=binary(seat)
    code,out,err=p.execute([cli,'whoami','--format','json'],cwd,env,30)
    if code: raise ValueError('Native Grok authentication check failed; no API fallback')
    data=json.loads(out)
    if not (data.get('isAuthenticated') and data.get('hasAccessToken')): raise ValueError('Native Grok access-token subscription login not verified')
    code,helptext,_=p.execute([cli,'--help'],cwd,env,30)
    required=('--tools','--no-subagents','--no-memory','--output-format','--model','--single','--permission-mode')
    if code or any(x not in helptext for x in required): raise ValueError('Native Grok lacks required no-tools headless flags')
    code,models,_=p.execute([cli,'models'],cwd,env,30)
    if code or not re.search(r'(?m)^\s*[-*]\s+'+re.escape(model)+r'(?:\s|$)',models): raise ValueError('Native Grok requested model absent from catalog')
    return cli
p.preflight=preflight
def command(seat,cli,model,response,prompt):
    if seat!='grok': return original_command(seat,cli,model,response,prompt)
    return [cli,'--model',model,'--reasoning-effort','high','--tools','','--no-memory','--no-subagents','--no-plan','--disable-web-search','--permission-mode','dontAsk','--output-format','json','--single',prompt],None
p.command=command
# The helper retains all raw output. Metadata uses portable command placeholders.
original_run=p.run_seat
def run_seat(seat,model,prompt,output,timeout):
    meta=original_run(seat,model,prompt,output,timeout)
    if 'command' in meta:
        cmd=meta['command']; cmd[0]=Path(cmd[0]).name
        if '--output-last-message' in cmd: cmd[cmd.index('--output-last-message')+1]='<temporary-response.md>'
        meta['command']=cmd
    (output/seat/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
    return meta
p.run_seat=run_seat
raise SystemExit(p.main())
