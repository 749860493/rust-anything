import json
import tempfile
import unittest
from unittest.mock import patch

import refresh


class RefreshTests(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
