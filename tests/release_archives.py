"""Exercise both release guards offline without running publication commands."""

import hashlib
from pathlib import Path
import subprocess
import tempfile
import unittest

import yaml


class ReleaseArchives(unittest.TestCase):
    def test_upload_guards(self):
        workflow = Path(__file__).resolve().parents[1] / ".github/workflows/release.yml"
        steps = yaml.safe_load(workflow.read_text())["jobs"]["host"]["steps"]
        for directory, upload in [
            ("target/distrib", "dist host "),
            ("artifacts", "gh release upload "),
        ]:
            index = next(i for i, step in enumerate(steps) if upload in step.get("run", ""))
            guard = steps[index - 1]
            self.assertEqual(guard["working-directory"], directory)
            self.assertNotIn("if", guard)
            with tempfile.TemporaryDirectory() as tmp:
                self.check_files(Path(tmp), guard["run"])

    def check_files(self, root, script):
        def check(success):
            result = subprocess.run(["bash", "-ec", script], cwd=root, capture_output=True)
            self.assertEqual(result.returncode, 0 if success else 1, result.stderr)

        archives = [
            root / "sonvik-x86_64-unknown-linux-gnu.tar.xz",
            root / "sonvik-aarch64-apple-darwin.tar.xz",
            root / "sonvik-x86_64-pc-windows-msvc.zip",
        ]
        for archive in archives:
            data = archive.name.encode()
            archive.write_bytes(data)
            Path(f"{archive}.sha256").write_text(
                f"{hashlib.sha256(data).hexdigest()} *{archive.name}\n\n"
            )
        check(True)
        for archive in archives:
            checksum = Path(f"{archive}.sha256")
            for path in (archive, checksum):
                original = path.read_bytes()
                path.unlink()
                check(False)
                path.write_bytes(b"")
                check(False)
                path.write_bytes(original)
            record = checksum.read_text()
            checksum.write_text(record.replace(archive.name, "other.zip"))
            check(False)
            checksum.write_text(record)
            data = archive.read_bytes()
            archive.write_bytes(data + b"corrupt")
            check(False)
            archive.write_bytes(data)


if __name__ == "__main__":
    unittest.main()
