#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLD="$DIR/cloudflared"
PORT="${1:-8080}"

if [ ! -f "$CLD" ]; then
    echo "Downloading cloudflared..."
    wget -q "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64" -O "$CLD"
    chmod +x "$CLD"
fi

cleanup() { kill 2>/dev/null || true; exit 0; }
trap cleanup SIGINT SIGTERM

echo "Starting HTTP server on port $PORT..."
python3 -c "
import http.server, os, sys
p = int(sys.argv[1])
d = sys.argv[2]
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **kw):
        super().__init__(*a, directory=d, **kw)
    def send_error(self, c, m=None):
        if c == 404:
            self.path = '/index.html'
            return self.do_GET()
        super().send_error(c, m)
class S(http.server.HTTPServer):
    allow_reuse_address = True
    def handle_error(self, *a):
        pass
S(('', p), H).serve_forever()
" "$PORT" "$DIR/dist" &
sleep 1

echo ""
echo "╔══════════════════════════════════════════════════╗"
echo "║                                                ║"
echo "║  Look for the URL below:                       ║"
echo "║  https://xxxx.trycloudflare.com                ║"
echo "║                                                ║"
echo "╚══════════════════════════════════════════════════╝"
echo ""
echo "Starting Cloudflare Tunnel..."
echo ""

"$CLD" tunnel --url "http://localhost:$PORT"
