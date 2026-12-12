"""Shared fixture validation library; check-scripted-decisions-fixture.py is the CLI."""
import hashlib
import json
import re


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON field: ' + key)
        result[key] = value
    return result


def validate(directory, revision):
    manifest = directory / 'fixture.json'
    require(not manifest.is_symlink() and manifest.is_file(), 'manifest must be an ordinary file')
    data = json.loads(manifest.read_text(), object_pairs_hook=unique)
    require(isinstance(data, dict), 'manifest must be a JSON object')
    require(set(data) == {'schema_version', 'layout_version', 'n', 'sdk_revision', 'artifacts'}, 'invalid scripted fixture metadata')
    for key, value in {'schema_version': 1, 'layout_version': 1, 'n': 8}.items():
        require(type(data[key]) is int and data[key] == value, 'invalid ' + key)
    require(re.fullmatch('[0-9a-f]{40}', revision) and data['sdk_revision'] == revision, 'fixture pin mismatch')
    require(isinstance(data['artifacts'], list) and len(data['artifacts']) == 2, 'invalid scripted fixture metadata')
    names = set()
    for artifact in data['artifacts']:
        require(isinstance(artifact, dict), 'artifact must be a JSON object')
        require(set(artifact) == {'filename', 'sha256'}, 'invalid scripted fixture metadata')
        name, digest = artifact['filename'], artifact['sha256']
        require(name in ('bzImage', 'initramfs.cpio') and name not in names, 'invalid artifact name')
        names.add(name)
        require(isinstance(digest, str) and re.fullmatch('[0-9a-f]{64}', digest), 'invalid artifact digest')
        path = directory / name
        require(not path.is_symlink() and path.is_file(), 'artifact must be an ordinary file')
        require(hashlib.sha256(path.read_bytes()).hexdigest() == digest, 'artifact checksum mismatch')
    return data
