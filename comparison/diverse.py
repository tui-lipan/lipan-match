"""Write a reproducible UTF-8 path list from six complete Git trees."""

import hashlib
import json
import sys
from urllib.request import urlopen

# The same revisions as the file comparison. See README.md for licenses.
REVISIONS = {
    "denoland/deno": "f7ed32e436c92e322f973cd8152ea5f64ef8a39a",
    "golang/go": "01ca1818d219ff6f997ece77841609dd862382e8",
    "gohugoio/hugo": "19ff9e7099a63b27e8a8c1c8c5a40311f0d44220",
    "BurntSushi/ripgrep": "4649aa9700619f94cf9c66876e9549d83420e16c",
    "vitejs/vite": "e911e790d353f6849e5861cdea657f1ced694362",
    "microsoft/vscode": "1c91914aed890a383db08033967cda600038c34a",
}
EXPECTED_SHA256 = "452525fbce82082838c2095f01828af68bddbd084bb8284341808aa0566d988d"


def files(repo, revision):
    url = f"https://api.github.com/repos/{repo}/git/trees/{revision}?recursive=1"
    with urlopen(url, timeout=60) as response:
        tree = json.load(response)
    if tree["truncated"]:
        raise ValueError(f"Incomplete tree for {repo}")
    name = repo.split("/")[1]
    for entry in tree["tree"]:
        if entry["type"] == "blob":
            yield f"{name}/{entry['path']}\n"


if __name__ == "__main__":
    paths = sorted(path for repo, rev in REVISIONS.items() for path in files(repo, rev))
    data = "".join(paths).encode("utf-8")
    if hashlib.sha256(data).hexdigest() != EXPECTED_SHA256:
        sys.exit("Unexpected corpus. Check the pinned repositories and file names.")
    sys.stdout.buffer.write(data)
