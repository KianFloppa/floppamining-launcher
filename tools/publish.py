#!/usr/bin/env python3
"""Put build files on the GitHub release "downloads" (2026-12-05). Every game and launcher release uses this instead of
committing builds to main: release files don't count towards the repo size, so the repo stops growing.

    python3 tools/publish.py FILE [FILE ...]          # e.g. ../fmbuild/publish/FloppaAim-0.2.5.zip

AI sessions can't create GitHub releases themselves, so this pushes the files to the branch `incoming` (one fresh commit
that holds only them under builds/, plus publish.yml, since GitHub runs the pushed commit's workflow; a blob .../files/<sha>.zst keeps its name) and the workflow "Publish builds"
(.github/workflows/publish.yml) uploads them to the release and deletes the branch. An unsigned Android apk
(FloppaMining-android-unsigned.apk) is signed by that workflow first. Then this waits until GitHub serves every file
with the same sha256 (up to 25 minutes) and exits 1 if one never shows up.

Download address of a file: URL + its name. From Python: `from publish import publish, assets, URL`.
"""
import hashlib, json, os, shutil, subprocess, sys, tempfile, time, urllib.request

REPO = "KianFloppa/floppamining-launcher"
URL = f"https://github.com/{REPO}/releases/download/downloads/"
REMOTE = f"https://github.com/{REPO}"


def _sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def assets():
    """{name: size} of every file on the release now ({} when it can't be read)."""
    try:
        out = subprocess.run(["gh", "api", f"repos/{REPO}/releases/tags/downloads", "--jq", ".id"], capture_output=True, text=True, check=True).stdout.strip()
        r = subprocess.run(["gh", "api", "--paginate", f"repos/{REPO}/releases/{out}/assets?per_page=100", "--jq", '.[] | "\\(.name) \\(.size)"'],
                           capture_output=True, text=True, check=True).stdout
    except Exception:
        try:
            d = json.load(urllib.request.urlopen(f"https://api.github.com/repos/{REPO}/releases/tags/downloads", timeout=60))
            r = "".join(f"{a['name']} {a['size']}\n" for a in d.get("assets", []))   # first 30 only, without gh
        except Exception:
            return {}
    return {n: int(s) for n, s in (l.rsplit(" ", 1) for l in r.splitlines() if " " in l)}


def _branch_busy():
    r = subprocess.run(["git", "ls-remote", "--heads", REMOTE, "incoming"], capture_output=True, text=True)
    return bool(r.stdout.strip())


def _served(name, want, tries=150):
    for _ in range(tries):
        try:
            data = urllib.request.urlopen(URL + name + f"?x={int(time.time())}", timeout=180).read()
            if hashlib.sha256(data).hexdigest() == want:
                return True
        except Exception:
            pass
        time.sleep(10)
    return False


def publish(files, log=print):
    files = [os.path.abspath(f) for f in files]
    for f in files:
        if not os.path.isfile(f):
            sys.exit(f"publish: {f} is missing")
    have = assets()
    todo = [f for f in files if have.get(os.path.basename(f)) != os.path.getsize(f) or os.path.basename(f).startswith("FloppaMining-android")]
    if not todo:
        log("publish: every file is on the release already")
        return
    for _ in range(90):                                    # another release still being published: wait for it
        if not _branch_busy():
            break
        time.sleep(10)
    else:
        sys.exit("publish: the branch incoming is still there after 15 minutes (a Publish builds run stuck?)")
    tmp = tempfile.mkdtemp(prefix="publish-")
    try:
        run = lambda *c: subprocess.run(["git", *c], cwd=tmp, check=True, capture_output=True, text=True)
        run("init", "-q", "-b", "incoming")
        for f in todo:
            sub = "builds/files" if os.path.basename(os.path.dirname(f)) == "files" else "builds"
            os.makedirs(os.path.join(tmp, sub), exist_ok=True)
            shutil.copy2(f, os.path.join(tmp, sub, os.path.basename(f)))
        # GitHub runs the workflow file of the pushed commit, so the commit carries publish.yml (from main)
        wf = os.path.join(tmp, ".github", "workflows")
        os.makedirs(wf)
        here = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), ".github", "workflows", "publish.yml")
        if os.path.exists(here):
            shutil.copy2(here, os.path.join(wf, "publish.yml"))
        else:
            with open(os.path.join(wf, "publish.yml"), "wb") as o:
                o.write(urllib.request.urlopen(f"https://raw.githubusercontent.com/{REPO}/main/.github/workflows/publish.yml", timeout=60).read())
        run("add", "-A")
        run("-c", "user.name=KianFloppa", "-c", "user.email=KianFloppa@users.noreply.github.com", "commit", "-q", "-m",
            "Builds to publish: " + ", ".join(os.path.basename(f) for f in todo)[:400])
        run("push", "-q", REMOTE, "incoming:incoming")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    log(f"publish: pushed {len(todo)} files, waiting for the release")
    for f in todo:
        n = os.path.basename(f)
        if n == "FloppaMining-android-unsigned.apk":
            continue                                       # comes out signed as FloppaMining-android.apk
        if not _served(n, _sha(f)):
            sys.exit(f"publish: {n} isn't served right from the release (Actions > Publish builds)")
    log("publish: all files served from " + URL)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    publish(sys.argv[1:])
