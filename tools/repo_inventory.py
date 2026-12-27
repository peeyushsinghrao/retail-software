#!/usr/bin/env python3
"""Stage 1-2 inventory: for each repo, record existence, default branch, HEAD SHA, licence files, manifest licences,
README head (archive notices), top-level tree, last commit date. Shallow, blob-filtered, no checkout.
Clones go to reference-repos/<owner>__<repo> (read-only references, git-ignored). Output: reference-repos/_meta/<name>.json"""
import json, os, re, subprocess, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent / "reference-repos"
REPOS = [l.split()[0] for l in open(sys.argv[1]) if l.strip() and not l.startswith("#")]
def sh(args, cwd=None, t=900):
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, timeout=t); return p.returncode, p.stdout, p.stderr
LIC = re.compile(r"^(LICEN[CS]E|COPYING|NOTICE|COPYRIGHT)([._-].*)?$", re.I)
for url in REPOS:
    owner, name = url.rstrip("/").split("/")[-2:]; key = f"{owner}__{name}"; out = ROOT / "_meta" / f"{key}.json"
    if out.exists(): continue
    rec = {"url": url, "key": key}
    try:
        rc, o, e = sh(["git", "ls-remote", "--symref", url, "HEAD"], t=120)
        if rc != 0:
            rec["exists"] = False; rec["error"] = e.strip()[-300:]; out.write_text(json.dumps(rec, indent=1)); print("MISSING", url, flush=True); continue
        rec["exists"] = True
        m = re.search(r"ref: refs/heads/(\S+)\s+HEAD", o); rec["default_branch"] = m.group(1) if m else None
        m = re.search(r"^([0-9a-f]{40})\s+HEAD", o, re.M); rec["head_sha"] = m.group(1) if m else None
        d = ROOT / key
        if not d.exists():
            rc, o, e = sh(["git", "clone", "-q", "--depth", "1", "--filter=blob:none", "--no-checkout", url, str(d)])
            if rc != 0: rec["clone_error"] = e.strip()[-300:]; out.write_text(json.dumps(rec, indent=1)); print("CLONEFAIL", url, flush=True); continue
        g = lambda *a: sh(["git", "-C", str(d), *a])[1]
        rec["last_commit"] = g("log", "-1", "--format=%cI %s").strip()[:160]
        top = g("ls-tree", "--name-only", "HEAD").split()
        rec["top_level"] = top[:80]
        rec["file_count"] = len(g("ls-tree", "-r", "--name-only", "HEAD").splitlines())
        lic = {}
        for f in top:
            if LIC.match(f):
                lic[f] = g("show", f"HEAD:{f}")[:1500]
        rec["licence_files"] = lic
        man = {}
        for f in ("package.json", "pyproject.toml", "setup.py", "setup.cfg", "Cargo.toml", "pubspec.yaml", "composer.json", "build.gradle", "pom.xml", "project.clj", "deps.edn", "go.mod"):
            if f in top:
                txt = g("show", f"HEAD:{f}")
                mm = re.search(r'["\']?licen[cs]e["\']?\s*[:=]\s*(\{[^}]*\}|"[^"]*"|\'[^\']*\'|[^\n,]+)', txt, re.I)
                man[f] = mm.group(1).strip()[:200] if mm else "(no licence field found)"
        rec["manifest_licence"] = man
        for f in ("README.md", "README.rst", "README", "readme.md", "README.txt"):
            if f in top:
                rd = g("show", f"HEAD:{f}"); rec["readme_head"] = rd[:2500]
                rec["readme_flags"] = sorted({w for w in ("archived", "deprecated", "no longer maintained", "unmaintained", "moved", "read-only") if w in rd.lower()})
                break
    except subprocess.TimeoutExpired:
        rec["timeout"] = True
    out.write_text(json.dumps(rec, indent=1)); print("OK" if rec.get("head_sha") else "PARTIAL", url, flush=True)
print("ALLDONE", flush=True)
