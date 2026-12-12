#!/usr/bin/env python3
"""Validate the pinned fixture manifest and both booted artifact digests."""
import hashlib
import json
from pathlib import Path
import re
import sys


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON field: ' + key)
        result[key] = value
    return result


def validate(directory, revision):
    data = json.loads((directory / 'fixture.json').read_text(), object_pairs_hook=unique)
    assert set(data) == {'schema_version', 'layout_version', 'n', 'sdk_revision', 'artifacts'}
    for key, value in {'schema_version': 1, 'layout_version': 1, 'n': 8}.items():
        assert type(data[key]) is int and data[key] == value, 'invalid ' + key
    assert re.fullmatch('[0-9a-f]{40}', revision) and data['sdk_revision'] == revision, 'fixture pin mismatch'
    assert isinstance(data['artifacts'], list) and len(data['artifacts']) == 2
    names = set()
    for artifact in data['artifacts']:
        assert set(artifact) == {'filename', 'sha256'}
        name, digest = artifact['filename'], artifact['sha256']
        assert name in ('bzImage', 'initramfs.cpio') and name not in names, 'invalid artifact name'
        names.add(name)
        assert isinstance(digest, str) and re.fullmatch('[0-9a-f]{64}', digest), 'invalid artifact digest'
        assert hashlib.sha256((directory / name).read_bytes()).hexdigest() == digest, 'artifact checksum mismatch'
    return data


if __name__ == '__main__':
    root = Path(__file__).resolve().parent.parent
    revision = (root / 'ci/scripted-decisions-guest-sdk.rev').read_text().strip()
    print(json.dumps(validate(Path(sys.argv[1]), revision), sort_keys=True))
