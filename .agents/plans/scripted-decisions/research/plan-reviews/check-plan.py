#!/usr/bin/env python3
"""Read-only checks for this plan; run from any checkout location."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

if not __debug__:
    raise SystemExit('Plan checks require Python assertions; omit -O and unset PYTHONOPTIMIZE.')

plan = Path(__file__).resolve().parents[2]
repo = plan.parents[2]
reviews = plan / 'research/plan-reviews'
assert plan.is_relative_to(repo)


def check_publication():
    panel = json.loads((plan / 'research/panel-completion.json').read_text())
    confirmation = json.loads((reviews / 'focused/confirmation.json').read_text())
    packets = [(phase['prompt'], phase['new_output_directory'], phase['prompt_sha256'])
               for phase in panel['phases']]
    packets += [(f'plan-reviews/focused/{part}-packet.md',
                 f'plan-reviews/focused/{part}-pass-1', result['packet_sha256'])
                for part, result in confirmation['packet_parts'].items()]
    expected = {'request.md': (None, None)}
    for packet, directory, original in packets:
        prompt = f'{directory}/prompt.md'
        assert (plan / 'research' / packet).read_bytes() == (plan / 'research' / prompt).read_bytes()
        for path in (packet, prompt):
            assert path not in expected
            expected[path] = (f'{directory}/manifest.json', original)
    redaction_entries = json.loads((plan / 'research/prompt-redactions.json').read_text())
    redactions = {item['path']: item for item in redaction_entries}
    assert len(redactions) == len(redaction_entries)
    assert set(redactions) == set(expected)
    for item in redaction_entries:
        assert isinstance(item['before_sha256'], str)
        assert re.fullmatch(r'[0-9a-f]{64}', item['before_sha256'])
        manifest, original = expected[item['path']]
        assert item['manifest'] == manifest
        if original is not None:
            assert item['original_sha256'] == original
        assert hashlib.sha256((plan / 'research' / item['path']).read_bytes()).hexdigest() == item['redacted_sha256']
        if item['manifest'] is None:
            assert item['path'] == 'request.md'
            assert item['original_sha256'] == item['before_sha256']
        else:
            seats = json.loads((plan / 'research' / item['manifest']).read_text())
            assert {seat['prompt_sha256'] for seat in seats} == {item['original_sha256']}
    for packet, directory, _ in packets:
        assert redactions[packet]['before_sha256'] == redactions[f'{directory}/prompt.md']['before_sha256']
    assert confirmation['status'] == 'complete' and confirmation['plan_status'] == 'Ready'
    assert confirmation['retries'] == 0 and confirmation['splits'] == 1
    for part, result in confirmation['packet_parts'].items():
        packet = (reviews / f'focused/{part}-packet.md').read_bytes()
        redaction = redactions[f'plan-reviews/focused/{part}-packet.md']
        assert len(packet) <= 98304
        assert type(result['packet_bytes']) is int and 0 < result['packet_bytes'] <= 98304
        assert redaction['original_sha256'] == result['packet_sha256']
        assert hashlib.sha256(packet).hexdigest() == redaction['redacted_sha256']
        assert result['timeout_seconds'] == 1800 and result['background'] and result['polled_to_completion']
        assert (reviews / f'focused/{part}-pass-1/prompt.md').read_bytes() == packet
        assert set(result['seats']) == {'opus', 'sol', 'grok'}
        for seat in result['seats'].values():
            assert seat['status'] == 'complete' and seat['exit_code'] == 0
            response = reviews / 'focused' / seat['response']
            assert hashlib.sha256(response.read_bytes()).hexdigest() == seat['response_sha256']
    numbered = sorted(plan.glob('[0-9][0-9]-*.md'))
    assert len(numbered) == 6
    assert [path.name[:2] for path in numbered] == ['00', '01', '02', '03', '04', '05']
    inventory = json.loads((plan / 'research/final-plan-inventory.json').read_text())
    assert set(inventory) == {path.name for path in numbered}
    for name, expected in inventory.items():
        assert hashlib.sha256((plan / name).read_bytes()).hexdigest() == expected, name
    cli_paths = {
        'contract-worker-pass-1/grok/stdout.jsonl',
        'contract-worker-pass-1/opus/stdout.jsonl',
        'fixture-gates-pass-1/grok/stdout.jsonl',
        'fixture-gates-pass-1/grok/response.md',
        'fixture-gates-pass-1/opus/stdout.jsonl',
        'fixture-gates-pass-1/opus/response.md',
        'contract-worker-run.log',
        'fixture-gates-run.log',
    }
    cli_redactions = json.loads((reviews / 'focused/artifact-redactions.json').read_text())
    assert len(cli_redactions) == len(cli_paths)
    assert {item['path'] for item in cli_redactions} == cli_paths
    for item in cli_redactions:
        assert hashlib.sha256((reviews / 'focused' / item['path']).read_bytes()).hexdigest() == item['redacted_sha256']
    print('PASS: publication digests, original seat manifests and focused confirmation')

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--publication', action='store_true', help='Verify published review provenance without historical source snapshots')
if parser.parse_args().publication:
    check_publication()
    raise SystemExit(0)

numbered = sorted(plan.glob('[0-9][0-9]-*.md'))
assert len(numbered) == 6
assert [p.name[:2] for p in numbered] == ['00', '01', '02', '03', '04', '05']
active = numbered + [plan / 'research/decision.md', plan / 'research/verification.md', reviews / 'dispositions.md', reviews / 'focused/packet.md']
links = 0
for path in active:
    text = path.read_text()
    assert not re.search(r'/(?:home|Users|root|tmp)/|\b(?:ghp_|sk-proj-|xai-)[A-Za-z0-9]{12,}', text), path.name
    assert not any(line.rstrip() != line for line in text.splitlines()), path.name
    for target in re.findall(r'\[[^\]]*\]\(([^)]+)\)', text):
        if re.match(r'^(?:https?://|mailto:|#)', target):
            continue
        target = target.split('#')[0]
        assert (path.parent / target).exists(), (path.name, target)
        links += 1
print(f'PASS: six numbered files, {links} active-document links, containment/privacy/whitespace')
ctx = json.loads(re.search(r'```json\n(.*?)\n```', numbered[0].read_text(), re.S)[1])['application_context']
assert ctx['has_active_users'] is False and ctx['backward_compatibility_required'] is False
assert ctx['feature_flags'] == 'not-applicable'
raw = '\0'.join(['implementation-plan-application-context-v1', 'false', 'false', ctx['feature_flags'], ctx['confirmed_at']])
assert hashlib.sha256(raw.encode()).hexdigest() == ctx['confirmation_digest']
print('PASS: application context and confirmation digest')
for inventory in [plan / 'research/source-inventory.json', reviews / 'verified-source-inventory.json']:
    for name, expected in json.loads(inventory.read_text()).items():
        assert hashlib.sha256((repo / name).read_bytes()).hexdigest() == expected, name
for name, expected in json.loads((reviews / 'immutable-reviews.json').read_text()).items():
    assert hashlib.sha256((reviews / name).read_bytes()).hexdigest() == expected, name
print('PASS: original and expanded source inventories; immutable reviews/snapshot.sha')
source = None
count = 0
for line in (reviews / 'focused/source-evidence.md').read_text().splitlines():
    heading = re.match(r'^## (.+):\d+$', line)
    if heading:
        source = heading[1]
    numbered_line = re.match(r'^(\d+): (.*)$', line)
    if numbered_line:
        assert (repo / source).read_text().splitlines()[int(numbered_line[1]) - 1] == numbered_line[2], (source, numbered_line[1])
        count += 1
print(f'PASS: {count} source quotation lines match the cited actual files/lines')
text = (reviews / 'dispositions.md').read_text()
for reviewer, total in [('Fable', 17), ('Astra', 15)]:
    assert list(map(int, re.findall(r'\| ' + reviewer + r' F(\d+) \|', text))) == list(range(1, total + 1))
    rows = re.findall(r'\| ' + reviewer + r' F\d+ \| ([^|]+) \|', text)
    assert all(x.strip() in ['accepted', 'partially accepted', 'rejected', 'deferred'] for x in rows)
print('PASS: every Fable/Astra finding has exactly one disposition')
for key, values in json.loads((plan / 'research/digest-probe.json').read_text()).items():
    if key not in ['A', 'B']:
        continue
    node = 0
    digest = 0xcbf29ce484222325
    digests = [f'{digest:016x}']
    for step, packed in enumerate(values['packed']):
        node = 2 * node + 1 + (packed >> 8)
        for byte in step.to_bytes(4, 'little') + packed.to_bytes(4, 'little') + node.to_bytes(4, 'little'):
            digest = ((digest ^ byte) * 0x100000001b3) & ((1 << 64) - 1)
        digests.append(f'{digest:016x}')
    assert node == values['final_node'] and digests == values['digests_hex']
print('PASS: independent arithmetic recomputation of A/B golden vectors')
all_plan = '\n'.join(f.read_text() for f in numbered)
expected = {
    'two_scripts_diverge', 'dhilog_replays_20x', 'exhausted_fails_typed',
    'unused_and_reset', 'shared_prefix_before_k', 'same_branch_repeats',
    'frame_capture_error_before_first_frame', 'fork_starts_empty',
    'resealed_wrong_end_diverges',
}
assert set(re.findall(r'linux_scripted_decisions_([a-z0-9_]+)', all_plan)) == expected
assert 'exact seven names' not in all_plan
assert 'Status: Ready' in numbered[0].read_text() or 'Status: Blocked' in numbered[0].read_text()
assert 'pio_in_checked' in all_plan and 'commit_inject_in' in all_plan
assert 'TOO_LONG=5' in all_plan and 'optional uint32 entry_index=2' in all_plan
assert 'scripted_decision_tree_model_golden_vectors' in all_plan
print('PASS: nine live acceptance names and cross-file API/test consistency')
status = subprocess.check_output(['git', 'status', '--porcelain=v1', '--untracked-files=all'], cwd=repo, text=True)
assert all(line[3:].startswith('.agents/plans/scripted-decisions/') for line in status.splitlines()), 'changes outside plan'
assert not subprocess.check_output(['git', 'status', '--porcelain=v1'], cwd=repo / '../guest-sdk', text=True)
subprocess.run(['git', 'diff', '--check'], cwd=repo, check=True)
print('PASS: only plan files dirty; read-only SDK clean; git diff --check')
check_publication()
for reviewer, part, n in [('Opus', 'contract-worker', 7), ('Opus', 'fixture-gates', 9), ('Sol', 'fixture-gates', 2), ('Grok', 'contract-worker', 9), ('Grok', 'fixture-gates', 7)]:
    ids = list(map(int, re.findall(r'^\| Focused ' + reviewer + ' ' + part + r' F(\d+) \|', text, re.M)))
    assert ids == list(range(1, n + 1)), (reviewer, part)
counts = json.loads((reviews / 'counts.json').read_text())
assert sum(sum(values.values()) for values in counts.values()) == 66
assert sum(values['accepted'] for values in counts.values()) == 52
assert sum(values['partially accepted'] for values in counts.values()) == 13
assert sum(values['rejected'] for values in counts.values()) == 1
assert sum(values['deferred'] for values in counts.values()) == 0
print('PASS: six completed timeout-1800 CLI responses, two verified redacted packet parts, all 66 dispositions/counts, final inventory and redaction ledger')
