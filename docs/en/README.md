# English documentation

This is the synchronized English edition. The [project brief](project-brief.md) preserves the initial context; for the approved normative baseline, start with [Vision and scope](01-vision-and-scope.md) and continue in numerical order. The Spanish edition is canonical.

## Local demo

With Python 3 and Rust 1.89 or later, open two terminals in the repository root. Start the local server in the first terminal:

```bash
python3 -m http.server 8081 --bind 127.0.0.1 --directory examples
```

On Windows, use `py -3` if `python3` is unavailable.

Run the demo in the second terminal:

```bash
cargo run -- run examples/demo.yaml
```

Sonvik requests `/request.yaml`, prints `PASS 200` with the duration, and exits with code `0`. To see a failure, temporarily set `expect.status` to `404` in `examples/demo.yaml` and run the command again. Sonvik prints `FAIL expected 404, received 200` and exits with code `1`.

Restore `200` and stop the server with `Ctrl+C`. If port `8081` is busy, choose another port and update the URL in `examples/demo.yaml`.
