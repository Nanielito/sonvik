import json
from http.server import BaseHTTPRequestHandler, HTTPServer


class DemoHandler(BaseHTTPRequestHandler):
    def do_POST(self):
        if self.path != "/users":
            self.send_error(404)
            return

        try:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= 65_536:
                raise ValueError("invalid body length")
            self.connection.settimeout(2)
            body = self.rfile.read(length)
            if len(body) != length:
                raise ValueError("incomplete body")
            user = json.loads(body)
        except (ValueError, OSError, RecursionError):
            self.send_error(400)
            return

        name = user.get("name") if isinstance(user, dict) else None
        if not isinstance(name, str) or not name.strip():
            self.send_error(400)
            return

        self.send_response(201)
        self.send_header("Content-Length", "0")
        self.end_headers()


if __name__ == "__main__":
    with HTTPServer(("127.0.0.1", 8080), DemoHandler) as server:
        print("Demo server listening on http://127.0.0.1:8080", flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
