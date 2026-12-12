#!/usr/bin/env python3
"""Reject stale, partial or substituted scripted replay acceptance evidence."""
import json
from pathlib import Path
import re
import sys


def unique(pairs):
    data = {}
    for key, value in pairs:
        assert key not in data, 'duplicate evidence field'
        data[key] = value
    return data


def digest(value, size=64):
    assert isinstance(value, str) and re.fullmatch('[0-9a-f]{' + str(size) + '}', value), 'invalid digest'


def validate(data):
    root = Path(__file__).resolve().parent.parent
    assert data['schema_version'] == 1
    assert data['sdk_revision'] == (root / 'ci/scripted-decisions-guest-sdk.rev').read_text().strip()
    digest(data['sdk_revision'], 40)
    digest(data['root_snapshot_id'])
    assert len(data['artifacts']) == 2
    assert {a['filename'] for a in data['artifacts']} == {'bzImage', 'initramfs.cpio'}
    for artifact in data['artifacts']:
        assert set(artifact) == {'filename', 'sha256'}
        digest(artifact['sha256'])
    assert len(data['reserved_cores']) >= 2 and len(set(data['reserved_cores'])) == len(data['reserved_cores'])
    assert all(type(c) is int and c >= 0 for c in data['reserved_cores'])
    assert data['capabilities'] == {'kvm_rw': True, 'dirty_ring': True, 'retired_counter': True}
    scripts = {key: [{'kind': 64, 'arg': int(key == 'B' and i == 4)} for i in range(8)] for key in ('A', 'B')}
    assert data['scripts'] == scripts
    recordings = data['recordings']
    assert len(recordings) == 2 and {r['script_id'] for r in recordings} == {'A', 'B'}
    assert len({r['recording_hash'] for r in recordings}) == 2, 'branches did not diverge'
    for recording in recordings:
        digest(recording['log_id'])
        digest(recording['recording_hash'])
        assert type(recording['end_icount']) is int and recording['end_icount'] > 0
        assert recording['query_names'] == ['decision-tree.step.' + str(i) for i in range(8)]
        assert recording['inject_tuple_equality'] == 'engine_enforced'
        replays = recording['replays']
        assert len(replays) == 20
        assert sorted(r['ordinal'] for r in replays) == list(range(1, 21)), 'missing/duplicate replay ordinal'
        for replay in replays:
            assert type(replay['ordinal']) is int
            assert replay['observed_hash'] == recording['recording_hash']
            assert replay['verify_done_end_icount'] == recording['end_icount']
            assert replay['divergence'] is None
    # Public evidence contains only enumerated fields: no host paths or payloads.
    assert set(data) == {'schema_version', 'sdk_revision', 'artifacts', 'root_snapshot_id', 'scripts', 'reserved_cores', 'capabilities', 'recordings'}
    for recording in recordings:
        assert set(recording) == {'script_id', 'log_id', 'recording_hash', 'end_icount', 'query_names', 'inject_tuple_equality', 'replays'}
        for replay in recording['replays']:
            assert set(replay) == {'ordinal', 'observed_hash', 'verify_done_end_icount', 'divergence'}


if __name__ == '__main__':
    validate(json.loads(Path(sys.argv[1]).read_text(), object_pairs_hook=unique))
    print('validated A/B recordings and all 40 strict live replay completions')
