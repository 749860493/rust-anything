import unittest
from unittest import mock

from discover import discover_prs


class DiscoveryTests(unittest.TestCase):
    def test_regular_owner_merge_discovers_contributor_pr(self):
        responses = {
            "repos/acme/project/compare/old...new": [[{"commits": [{"sha": "merge"}]}]],
            "repos/acme/project/commits/merge/pulls": [[{
                "number": 42,
                "merged_at": "2026-12-13T10:00:00Z",
                "merge_commit_sha": "merge",
                "user": {"login": "contributor"},
            }]],
        }
        self.assertEqual(
            discover_prs("acme/project", "old", "new", responses.__getitem__),
            [42],
        )

    def test_grouped_merge_deduplicates_recipients_and_ignores_old_prs(self):
        responses = {
            "repos/acme/project/compare/old...new": [[{"commits": [
                {"sha": "first"},
                {"sha": "second"},
                {"sha": "third"},
            ]}]],
            "repos/acme/project/commits/first/pulls": [[
                {"number": 10, "merged_at": "now", "merge_commit_sha": "first",
                 "user": {"login": "Alice"}},
                {"number": 8, "merged_at": "then", "merge_commit_sha": "outside",
                 "user": {"login": "old-contributor"}},
            ]],
            "repos/acme/project/commits/second/pulls": [[
                {"number": 11, "merged_at": "now", "merge_commit_sha": "second",
                 "user": {"login": "alice"}},
            ]],
            "repos/acme/project/commits/third/pulls": [[
                {"number": 12, "merged_at": "now", "merge_commit_sha": "third",
                 "user": {"login": "Bob"}},
            ]],
        }
        self.assertEqual(
            discover_prs("acme/project", "old", "new", responses.__getitem__),
            [10, 12],
        )

    def test_squash_merge_is_discovered(self):
        responses = {
            "repos/acme/project/compare/old...new": [[{"commits": [{"sha": "squash"}]}]],
            "repos/acme/project/commits/squash/pulls": [[{
                "number": 23, "merged_at": "now", "merge_commit_sha": "squash",
                "user": {"login": "squash-author"},
            }]],
        }
        self.assertEqual(
            discover_prs("acme/project", "old", "new", responses.__getitem__),
            [23],
        )

    def test_direct_push_and_initial_push_do_not_discover_prs(self):
        pages = mock.Mock()
        self.assertEqual(discover_prs("acme/project", "old", "new", pages), [])
        pages.assert_not_called()
        self.assertEqual(discover_prs("acme/project", "0" * 40, "new", pages), [])
        pages.assert_not_called()


if __name__ == "__main__":
    unittest.main()
