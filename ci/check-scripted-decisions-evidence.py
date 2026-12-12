#!/usr/bin/env python3
"""Reject stale, partial or substituted scripted replay acceptance evidence."""
import json
import os
from pathlib import Path
import re
import sys
from scripted_decisions_fixture import validate as validate_fixture


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    data = {}
    for key, value in pairs:
        require(key not in data, 'duplicate evidence field')
        data[key] = value
    return data


def digest(value, size=64):
    require(isinstance(value, str) and re.fullmatch('[0-9a-f]{' + str(size) + '}', value), 'invalid digest')


def validate(data, fixture, reserved_spec='2-5'):
    root = Path(__file__).resolve().parent.parent
    require(type(data['schema_version']) is int and data['schema_version'] == 1, 'invalid scripted evidence metadata')
    require(data['sdk_revision'] == (root / 'ci/scripted-decisions-guest-sdk.rev').read_text().strip(), 'invalid scripted evidence metadata')
    digest(data['sdk_revision'], 40)
    digest(data['root_snapshot_id'])
    require(len(data['artifacts']) == 2, 'invalid scripted evidence metadata')
    require({a['filename'] for a in data['artifacts']} == {'bzImage', 'initramfs.cpio'}, 'invalid scripted evidence metadata')
    for artifact in data['artifacts']:
        require(set(artifact) == {'filename', 'sha256'}, 'invalid scripted evidence metadata')
        digest(artifact['sha256'])
    require(len(data['reserved_cores']) == 2 and len(set(data['reserved_cores'])) == len(data['reserved_cores']), 'invalid scripted evidence metadata')
    require(all(type(c) is int and c >= 0 for c in data['reserved_cores']), 'invalid scripted evidence metadata')
    require(all(type(value) is bool for value in data['capabilities'].values()), 'capabilities must be booleans')
    require(data['capabilities'] == {'kvm_rw': True, 'dirty_ring': True, 'retired_counter': True}, 'invalid scripted evidence metadata')
    require(fixture['sdk_revision'] == data['sdk_revision'], 'prepared fixture revision mismatch')
    require(len(fixture['artifacts']) == 2 and {a['filename'] for a in fixture['artifacts']} == {'bzImage', 'initramfs.cpio'}, 'invalid prepared artifact set')
    expected = {a['filename']: a['sha256'] for a in fixture['artifacts']}
    observed = {a['filename']: a['sha256'] for a in data['artifacts']}
    require(observed == expected, 'prepared fixture artifact digests mismatch')
    if reserved_spec is not None:
        reserved = set()
        for part in reserved_spec.split(','):
            bounds = part.split('-')
            require(len(bounds) in (1, 2) and all(b.isdecimal() for b in bounds), 'invalid reserved core list')
            first, last = int(bounds[0]), int(bounds[-1])
            require(first <= last, 'invalid reserved core range')
            reserved.update(range(first, last + 1))
        require(set(data['reserved_cores']) <= reserved, 'reported cores outside reserved core list')
    scripts = {key: [{'kind': 64, 'arg': int(key == 'B' and i == 4)} for i in range(8)] for key in ('A', 'B')}
    require(all(type(entry['kind']) is int and type(entry['arg']) is int for entries in data['scripts'].values() for entry in entries), 'script entries must be integers')
    require(data['scripts'] == scripts, 'invalid scripted evidence metadata')
    recordings = data['recordings']
    require(len(recordings) == 2 and {r['script_id'] for r in recordings} == {'A', 'B'}, 'invalid scripted evidence metadata')
    require(len({r['recording_hash'] for r in recordings}) == 2, 'branches did not diverge')
    require(len({r['log_id'] for r in recordings}) == 2, 'branches must have distinct content-addressed logs')
    for recording in recordings:
        digest(recording['log_id'])
        digest(recording['recording_hash'])
        require(type(recording['end_icount']) is int and recording['end_icount'] > 0, 'invalid scripted evidence metadata')
        require(recording['query_names'] == ['decision-tree.step.' + str(i) for i in range(8)], 'invalid scripted evidence metadata')
        require(recording['inject_tuple_equality'] == 'engine_enforced', 'invalid scripted evidence metadata')
        replays = recording['replays']
        require(len(replays) == 20, 'invalid scripted evidence metadata')
        require(sorted(r['ordinal'] for r in replays) == list(range(1, 21)), 'missing/duplicate replay ordinal')
        for replay in replays:
            require(type(replay['ordinal']) is int, 'invalid scripted evidence metadata')
            require(replay['observed_hash'] == recording['recording_hash'], 'invalid scripted evidence metadata')
            require(type(replay['verify_done_end_icount']) is int, 'replay counter must be integer')
            require(replay['verify_done_end_icount'] == recording['end_icount'], 'invalid scripted evidence metadata')
            require(replay['divergence'] is None, 'invalid scripted evidence metadata')
    # Public evidence contains only enumerated fields: no host paths or payloads.
    require(set(data) == {'schema_version', 'sdk_revision', 'artifacts', 'root_snapshot_id', 'scripts', 'reserved_cores', 'capabilities', 'recordings'}, 'invalid scripted evidence metadata')
    for recording in recordings:
        require(set(recording) == {'script_id', 'log_id', 'recording_hash', 'end_icount', 'query_names', 'inject_tuple_equality', 'replays'}, 'invalid scripted evidence metadata')
        for replay in recording['replays']:
            require(set(replay) == {'ordinal', 'observed_hash', 'verify_done_end_icount', 'divergence'}, 'invalid scripted evidence metadata')


if __name__ == '__main__':
    path = Path(sys.argv[1])
    root = Path(__file__).resolve().parent.parent
    directory = Path(os.environ['DH_SCRIPTED_FIXTURE_DIR'])
    if not directory.is_absolute():
        directory = root / directory
    revision = (root / 'ci/scripted-decisions-guest-sdk.rev').read_text().strip()
    fixture = validate_fixture(directory, revision)
    validate(json.loads(path.read_text(), object_pairs_hook=unique), fixture, os.environ.get('DH_M7_ACCEPT_SLOT_CORES', '2-5'))
    print('validated A/B recordings and all 40 strict live replay completions')
