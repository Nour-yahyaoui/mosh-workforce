#!/usr/bin/env python3
"""Manual wall worker. Read credentials from a private file, never CLI args/URLs.
This is a transport client, not an AI provider or automatic tool runner.
"""
import argparse
import json
import os
from pathlib import Path
import sys
import urllib.error
import urllib.parse
import urllib.request

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--config', required=True, type=Path)
    parser.add_argument('--allow-loopback-http', action='store_true', help='Local integration testing only')
    sub = parser.add_subparsers(dest='action', required=True)
    sub.add_parser('check')
    answer = sub.add_parser('answer')
    answer.add_argument('--request-id', required=True)
    answer.add_argument('--file', required=True, type=Path, help='UTF-8 plain assistant answer; never executed')
    args = parser.parse_args()
    if os.name == 'posix' and args.config.stat().st_mode & 0o077:
        raise ValueError('Pairing bundle must be private: chmod 600 the config file')
    config = json.loads(args.config.read_text())
    url = urllib.parse.urlsplit(config['base_url'])
    local = args.allow_loopback_http and url.hostname in ('127.0.0.1', 'localhost') and url.scheme == 'http'
    if (url.scheme != 'https' and not local) or url.username or url.password or url.query or url.fragment:
        raise ValueError('Use an HTTPS base_url without credentials/query/fragment')
    sid = config['session_id']
    # Never put an arbitrary config value into a path.
    import uuid
    if str(uuid.UUID(sid)) != sid:
        raise ValueError('Invalid session ID')
    base = config['base_url'].rstrip('/') + '/api/wall/' + sid
    headers = {'Authorization': 'Bearer ' + config['worker_token'], 'Content-Type': 'application/json'}
    data = None
    if args.action == 'check':
        endpoint = '/pending'
    else:
        endpoint = '/answers'
        text = args.file.read_text(encoding='utf-8')
        if not text.strip() or len(text.encode()) > 128000:
            raise ValueError('Answer must contain 1–128000 UTF-8 bytes')
        data = json.dumps({'request_id': args.request_id, 'answer': text}).encode()
    req = urllib.request.Request(base + endpoint, data=data, headers=headers)
    opener = urllib.request.build_opener(NoRedirect())
    try:
        with opener.open(req, timeout=15) as response:
            payload = json.load(response)
    except urllib.error.HTTPError as exc:
        raise ValueError(f'Wall returned HTTP {exc.code}; check expiry, pairing, request ID or replay') from None
    # Server output is untrusted prompt data; never eval/execute it.
    print(json.dumps(payload, ensure_ascii=False, indent=2))

if __name__ == '__main__':
    try:
        main()
    except (ValueError, KeyError, OSError) as exc:
        # Deliberately exclude transport URLs/headers and raw exception strings.
        if isinstance(exc, ValueError): print(str(exc), file=sys.stderr)
        else: print('Unable to read private config/answer or reach wall server', file=sys.stderr)
        sys.exit(1)
