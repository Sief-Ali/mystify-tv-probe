#!/usr/bin/env python3
"""Tiny local JSON endpoint for testing the TV probe's HTTP client."""

from __future__ import annotations

import argparse
import json
import socket
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Handler(BaseHTTPRequestHandler):
    def do_GET(self) -> None:
        if self.path != "/hello":
            self.send_error(404, "Use GET /hello")
            return

        payload = {
            "message": "Hello from your local API!",
            "hostname": socket.gethostname(),
            "timestamp": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        }
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")

        self.send_response(200)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format_string: str, *args: object) -> None:
        print(f"[local-api] {self.address_string()} - {format_string % args}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="0.0.0.0", help="Bind interface (default: all interfaces)")
    parser.add_argument("--port", type=int, default=3000, help="HTTP port (default: 3000)")
    args = parser.parse_args()

    server = ThreadingHTTPServer((args.host, args.port), Handler)
    print(f"Local test API listening on http://{args.host}:{args.port}/hello")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping local API…")
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
