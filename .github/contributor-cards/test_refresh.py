import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import refresh


class RefreshTests(unittest.TestCase):
    def test_unrelated_render_failure_does_not_delay_thanks_or_drop_later_cards(self):
        data = {"people": [{"login": n} for n in ["alice", "bob", "carol"]]}
        events = []
        def build(login, data):
            events.append(login)
            if login == "bob":
                raise OSError("no image")
            return dict(login=login, tier="Contributor", rank=1, total=3, lang="en", prs=1)
        def run(*args):
            if "comment" in args:
                events.append("thanks")
                return ""
            return json.dumps({"author": {"login": "alice"}, "comments": []})
        with tempfile.TemporaryDirectory() as work, patch.object(refresh, "BRANCH", work), \
                patch.object(refresh.make, "WORK", work), patch.object(refresh, "run", side_effect=run), \
                patch.object(refresh, "load_with", return_value=data), patch.object(refresh.make, "build", side_effect=build), \
                patch.object(refresh, "comments", return_value=("d", {})), patch.object(refresh, "discuss", return_value="url"), \
                patch.object(refresh, "publish") as publish:
            self.assertFalse(refresh.refresh(42))
        self.assertEqual(events, ["alice", "thanks", "bob", "carol"])
        self.assertEqual([c.args[0] for c in publish.call_args_list], [["alice"], ["carol"]])

    @patch.object(refresh, "discuss", side_effect=[OSError(), "ok"])
    def test_retry_still_reaches_later_discussions_after_one_failure(self, discuss):
        data = {"people": [{"login": n} for n in ["alice", "bob", "carol"]]}
        self.assertFalse(refresh.reconcile_ranks(data, "alice", "d", {"bob": True, "carol": True}))
        self.assertEqual([c.args[0] for c in discuss.call_args_list], ["bob", "carol"])

    @patch.object(refresh, "publish")
    @patch.object(refresh, "load_with", return_value={"people": []})
    @patch.object(refresh.make, "build", return_value={
        "login": "contributor", "tier": "Contributor", "rank": 4,
        "total": 12, "lang": "en", "prs": 1,
    })
    @patch.object(refresh, "comments", return_value=("discussion", {}))
    @patch.object(refresh, "discuss", return_value="https://github.com/acme/project/discussions/1#discussioncomment-2")
    @patch.object(refresh, "run", side_effect=[
        json.dumps({"author": {"login": "contributor"}}),
        json.dumps({"comments": []}),
        "",
        json.dumps({"author": {"login": "contributor"}}),
        json.dumps({"comments": [{"body": refresh.THANKS}]}),
    ])
    def test_refresh_publishes_card_and_posts_thanks(
        self, run, discuss, comments, build, load_with, publish
    ):
        with tempfile.TemporaryDirectory() as work, patch.object(refresh.make, "WORK", work):
            self.assertTrue(refresh.refresh(42))
        publish.assert_called_once_with(["contributor"], "Cards for contributor after #42")
        build.assert_called_once()
        discuss.assert_called_once()
        self.assertEqual(run.call_count, 3)
        # Rebuilding an existing card should not send a second thank-you.
        with tempfile.TemporaryDirectory() as work, patch.object(refresh.make, "WORK", work):
            self.assertTrue(refresh.refresh(42))
        self.assertEqual(run.call_count, 5)
        self.assertEqual(sum(c.args[:3] == ("gh", "pr", "comment") for c in run.call_args_list), 1)

    @patch.object(refresh, "publish")
    @patch.object(refresh.make, "build")
    @patch.object(refresh, "run", return_value=json.dumps({"author": {"login": "erkamyaman"}}))
    def test_owner_is_excluded(self, run, build, publish):
        self.assertTrue(refresh.refresh(43))
        build.assert_not_called()
        publish.assert_not_called()

    @patch.object(refresh, "publish")
    @patch.object(refresh.make, "build")
    @patch.object(refresh, "run", return_value=json.dumps({"author": {"login": "dependabot[bot]"}}))
    def test_bot_is_excluded(self, run, build, publish):
        self.assertTrue(refresh.refresh(44))
        build.assert_not_called()
        publish.assert_not_called()



class PublishTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        self.origin, self.person, self.out = root / "origin.git", root / "person", root / "out"
        env = {"CARDS_GIT_NAME": "cards", "CARDS_GIT_EMAIL": "cards@example.com",
               "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
        for patcher in (patch.dict(os.environ, env), patch.object(refresh.make, "OUT", str(self.out)),
                        patch.object(refresh, "BRANCH", str(root / "branch"))):
            patcher.start()
            self.addCleanup(patcher.stop)

        refresh.run("git", "init", "-q", "--bare", str(self.origin))
        refresh.run("git", "init", "-q", str(self.person))
        self.git(self.person, "remote", "add", "origin", self.origin.as_uri())
        (self.person / "README.md").write_text("about the cards")
        self.commit_and_push("README")
        self.push_by_hand("bob")
        self.push_by_hand("carol")
        self.by_hand = {"README.md": "about the cards", "bob/card-dark.png": "by hand", "carol/card-dark.png": "by hand"}
        refresh.run("git", "clone", "-q", "--depth=1", "--branch", "contributors", self.origin.as_uri(), refresh.BRANCH)

    def git(self, folder, *args):
        return refresh.run("git", "-c", "user.name=person", "-c", "user.email=person@example.com", *args, cwd=folder).strip()

    def commit_and_push(self, message):
        self.git(self.person, "add", "-A")
        self.git(self.person, "commit", "-q", "-m", message)
        self.git(self.person, "push", "-q", "origin", "HEAD:refs/heads/contributors")

    def push_by_hand(self, login):
        self.git(self.person, "fetch", "-q", "origin", "contributors")
        self.git(self.person, "checkout", "-q", "--detach", "FETCH_HEAD")
        (self.person / login).mkdir()
        (self.person / login / "card-dark.png").write_text("by hand")
        self.commit_and_push(login)

    def pushes_in_between(self, logins):
        commit, waiting = refresh.commit, list(logins)

        def commit_after_push(message):
            if waiting:
                self.push_by_hand(waiting.pop(0))
            return commit(message)
        return patch.object(refresh, "commit", side_effect=commit_after_push)

    def build(self, login, text):
        folder = self.out / login
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "card-dark.png").write_text(text)
        (folder / ".avatar.png").write_text("not published")

    def tip(self):
        return self.git(self.origin, "rev-parse", "contributors")

    def commits(self):
        return int(self.git(self.origin, "rev-list", "--count", "contributors"))

    def published(self):
        names = self.git(self.origin, "ls-tree", "-r", "--name-only", "contributors").splitlines()
        return {name: self.git(self.origin, "show", f"contributors:{name}") for name in names}

    def test_every_run_leaves_one_commit_with_all_earlier_cards(self):
        self.assertEqual(self.commits(), 3)
        expected = dict(self.by_hand)
        for login, text in [("alice", "first"), ("dave", "first"), ("alice", "second"), ("bob", "second")]:
            self.build(login, text)
            refresh.publish([login], f"Cards for {login}")
            expected[f"{login}/card-dark.png"] = text
            self.assertEqual(self.published(), expected)
            self.assertEqual(self.commits(), 1)

    def test_pushes_by_somebody_else_in_between_are_kept(self):
        self.build("alice", "first")
        with self.pushes_in_between(["erin", "frank"]):
            refresh.publish(["alice"], "Cards for alice")
        self.assertEqual(self.published(), dict(self.by_hand, **{
            "alice/card-dark.png": "first", "erin/card-dark.png": "by hand", "frank/card-dark.png": "by hand"}))
        self.assertEqual(self.commits(), 1)

    def test_no_change_does_not_push(self):
        before = self.tip()
        self.build("bob", "by hand")
        refresh.publish(["bob"], "Same card as the one pushed by hand")
        self.assertEqual(self.tip(), before)
        self.build("alice", "first")
        refresh.publish(["alice"], "Cards for alice")
        published = self.tip()
        self.assertNotEqual(published, before)
        refresh.publish(["alice"], "Cards for alice again")
        self.assertEqual(self.tip(), published)

    def test_gives_up_without_overwriting_when_every_push_loses(self):
        others = [f"person-{n}" for n in range(refresh.PUSH_TRIES)]
        self.build("alice", "first")
        with self.pushes_in_between(others), self.assertRaises(subprocess.CalledProcessError):
            refresh.publish(["alice"], "Cards for alice")
        self.assertEqual(self.published(), dict(self.by_hand, **{f"{o}/card-dark.png": "by hand" for o in others}))


class StaleRankTests(unittest.TestCase):
    def test_retry_repairs_existing_discussion_even_when_publication_is_current(self):
        with tempfile.TemporaryDirectory() as branch, patch.object(refresh, "BRANCH", branch), \
                patch.object(refresh.make, "WORK", branch), patch.object(refresh, "gql") as gql:
            data = {"people": [{"login": "alice"}, {"login": "bob"}, {"login": "carol"}]}
            for rank, person in enumerate(data["people"], 1):
                folder = Path(branch, person["login"])
                folder.mkdir()
                stats = dict(person, rank=rank, total=3, tier="Contributor", prs=1)
                (folder / "stats.json").write_text(json.dumps(stats))
            self.assertEqual(refresh.stale_rank_logins(data), [])
            comment = {"id": "old", "url": "link", "body": "stale", "viewerCanUpdate": True}
            found = {"bob": comment}
            refresh.reconcile_ranks(data, "alice", "thread", found)
            gql.assert_called_once()
            self.assertEqual(gql.call_args.kwargs["c"], "old")
            comment["body"] = refresh.body("bob", branch)
            refresh.reconcile_ranks(data, "alice", "thread", found)
            gql.assert_called_once()

    def test_detects_changed_rank_and_total_only(self):
        with tempfile.TemporaryDirectory() as branch:
            people = [{"login": "alice"}, {"login": "bob"}, {"login": "carol"}]
            previous = {
                "alice": {"rank": 1, "total": 3},
                "bob": {"rank": 3, "total": 3},
                "carol": {"rank": 3, "total": 2},
            }
            for login, stats in previous.items():
                directory = os.path.join(branch, login)
                os.makedirs(directory)
                with open(os.path.join(directory, "stats.json"), "w", encoding="utf-8") as file:
                    json.dump(stats, file)

            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins({"people": people}),
                    ["bob", "carol"],
                )

    def test_missing_stats_are_rebuilt(self):
        with tempfile.TemporaryDirectory() as branch:
            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins({"people": [{"login": "alice"}]}),
                    ["alice"],
                )

    def test_excludes_current_pr_author(self):
        with tempfile.TemporaryDirectory() as branch:
            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins(
                        {"people": [{"login": "alice"}]},
                        exclude={"alice"},
                    ),
                    [],
                )

    def test_ignores_bot_accounts(self):
        with tempfile.TemporaryDirectory() as branch:
            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins(
                        {"people": [{"login": "dependabot[bot]"}]}
                    ),
                    [],
                )


if __name__ == "__main__":
    unittest.main()
