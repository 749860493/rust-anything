import json
import subprocess
import sys


def gh_pages(endpoint):
    result = subprocess.run(
        ["gh", "api", "--paginate", "--slurp", endpoint],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(result.stdout)


def discover_prs(repo, before, after, pages=gh_pages):
    if not before or not after or before == "0" * 40:
        return []

    compare = pages(f"repos/{repo}/compare/{before}...{after}")
    commits = [commit["sha"] for page in compare for commit in page.get("commits", [])]
    commit_set = set(commits)
    recipients = {}

    for sha in commits:
        associated = pages(f"repos/{repo}/commits/{sha}/pulls")
        for page in associated:
            for pr in page:
                merge_sha = pr.get("merge_commit_sha")
                author = (pr.get("user") or {}).get("login", "").strip()
                number = pr.get("number")
                if (
                    pr.get("merged_at")
                    and merge_sha in commit_set
                    and author
                    and number
                ):
                    recipients.setdefault(author.casefold(), number)

    return list(recipients.values())


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: discover.py OWNER/REPO BEFORE AFTER")
    print(" ".join(map(str, discover_prs(*sys.argv[1:]))))
