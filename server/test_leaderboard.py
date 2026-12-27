import concurrent.futures
import tempfile
import unittest
from datetime import datetime
from pathlib import Path
from unittest.mock import patch

import leaderboard as lb


class BoardTest(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.db = Path(d.name) / "test.db"
        lb.init(self.db)
        self.subject = lb.guest("a"*64)
        self.board = "invasion_score"

    def request(self, action, **payload):
        method = "GET" if action in ("me", "") else "POST"
        route = self.board + ("/" + action if action else "")
        return lb.execute(self.db, method, route, self.subject, payload)

    def play(self, score):
        uid = self.request("runs")["run_uid"]
        return self.request("submit", run_uid=uid, idempotency_key=uid, duration_ms=5000,
                            score_value=score)

    def test_identity_best_and_rename_existing_rows(self):
        self.play(1600)
        self.assertEqual(self.play(1200)["decision"], "ignored_not_better")
        self.play(3200)
        self.subject = lb.guest("b"*64)
        self.play(1800)
        self.subject = lb.guest("a"*64)
        self.assertEqual(self.request("me")["rank"], 1)
        self.board = "campus_trial"
        self.play(5000)
        self.request("profile", display_name="南湖之星")
        self.assertEqual(self.request("")["entries"][0]["display_name"], "南湖之星")
        self.board = "invasion_score"
        with self.assertRaises(lb.Denied):
            self.request("profile", display_name="第二次")
        self.assertEqual(self.request("")["entries"][0]["display_name"], "南湖之星")
        self.assertEqual(self.request("")["total"], 2)
        self.assertNotIn(self.subject, str(self.request("")))

    def test_editions_share_a_single_best_and_merge_verified_history(self):
        device = self.subject
        self.play(1100)
        self.board = "campus_trial"
        self.play(5000)
        self.subject = "verified-old-install"
        uid = self.request("runs")["run_uid"]
        self.request("submit", run_uid=uid, idempotency_key=uid, score_value=7000, duration_ms=7000)
        self.board = "invasion_score"
        uid = self.request("runs")["run_uid"]
        self.request("submit", run_uid=uid, idempotency_key=uid, score_value=4500,
                     duration_ms=8000, metadata={"edition": "pro"})
        self.request("profile", display_name="南湖同学")
        self.assertEqual(self.request("")["total"], 2)
        for _ in range(2):
            lb.merge_verified_device(self.db, device, self.subject)
        with self.assertRaises(ValueError):
            lb.merge_verified_device(self.db, lb.guest("b"*64), self.subject)
        self.assertEqual(self.play(1200)["decision"], "ignored_not_better")
        self.subject = device
        self.assertEqual(self.request("")["total"], 1)
        mine = self.request("me")
        self.assertEqual(mine["my_entry"]["score_value"], 4500)
        self.assertEqual(mine["my_entry"]["metadata"]["edition"], "pro")
        self.assertEqual(mine["display_name"], "南湖同学")
        with self.assertRaises(lb.Denied):
            self.request("profile", display_name="新名字")
        self.play(5300)
        self.assertEqual(self.request("")["total"], 1)
        self.board = "campus_trial"
        self.assertEqual(self.request("me")["my_entry"]["score_value"], 5000)
        self.assertEqual(self.request("")["total"], 1)

    def test_distinct_devices_with_the_same_name_are_not_merged(self):
        for key in ("a", "b"):
            self.subject = lb.guest(key*64)
            self.request("profile", display_name="同一个名字")
            self.play(3000)
        self.assertEqual(self.request("")["total"], 2)

    def test_server_clock_ends_at_same_time_next_month(self):
        for date, expected in [((2028, 1, 31), (2028, 2, 29)), ((2026, 12, 31), (2027, 1, 31))]:
            start = datetime(*date, 14, 30, tzinfo=lb.CN).timestamp()
            end = datetime(*expected, 14, 30, tzinfo=lb.CN).timestamp()
            self.assertEqual(lb.next_month(start), end)
        with patch("leaderboard.time.time", return_value=start):
            self.request("profile", display_name="小奶蛙")
        with patch("leaderboard.time.time", return_value=end - 1):
            with self.assertRaises(lb.Denied):
                self.request("profile", display_name="大奶蛙", next_change_at=0)
        with patch("leaderboard.time.time", return_value=end):
            self.request("profile", display_name="大奶蛙")

    def test_cannot_rename_via_score_or_use_another_device_receipt(self):
        uid = self.request("runs")["run_uid"]
        body = dict(run_uid=uid, idempotency_key=uid, duration_ms=1000, score_value=3000)
        with self.assertRaises(lb.Denied):
            self.request("submit", **body, display_name="非正常改名")
        self.subject = lb.guest("c"*64)
        with self.assertRaises(lb.Denied):
            self.request("submit", **body)
        self.subject = lb.guest("a"*64)
        receipt = self.request("submit", **body)
        body["score_value"] = 10000
        self.assertEqual(self.request("submit", **body), receipt)
        self.assertEqual(self.request("me")["my_entry"]["score_value"], 3000)

    def test_concurrent_rename_is_atomic(self):
        def attempt(name):
            try:
                self.request("profile", display_name=name)
                return 200
            except lb.Denied as e:
                return e.status
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            self.assertEqual(sorted(pool.map(attempt, ["新名字", "玩家1"])), [200, 429])

    def test_validation(self):
        for text in ["A", "1234567890123", "广告\n", "Ab c", "👻哈哈", "aDm1in", "官1方", "加微", "南\u200b湖"]:
            with self.assertRaises(lb.Denied, msg=text):
                self.request("profile", display_name=text)
        for text in ["南湖", "玩家123", "abcd12345678"]:
            lb.check_name(text)
        with self.assertRaises(lb.Denied):
            lb.guest(None)

    def test_trial_uses_fastest_time_and_name_is_not_a_device_key(self):
        self.board = "campus_trial"
        for token, times in [("a", [8200, 6600, 9000]), ("b", [7200])]:
            self.subject = lb.guest(token*64)
            self.request("profile", display_name="南湖玩家")
            for ms in times:
                uid = self.request("runs")["run_uid"]
                self.request("submit", run_uid=uid, idempotency_key=uid, duration_ms=ms, score_value=ms)
        rows = self.request("")["entries"]
        self.assertEqual([r["score_value"] for r in rows], [6600, 7200])
        self.assertEqual(self.request("me")["rank"], 2)

    def test_expired_and_cross_board_receipts(self):
        uid = self.request("runs")["run_uid"]
        body = dict(run_uid=uid, idempotency_key=uid, duration_ms=1000, score_value=1000)
        self.board = "campus_trial"
        with self.assertRaises(lb.Denied):
            self.request("submit", **body)
        self.board = "invasion_score"
        with patch("leaderboard.time.time", return_value=lb.time.time()+86500):
            with self.assertRaises(lb.Denied):
                self.request("submit", **body)
        self.assertEqual(self.request("")["total"], 0)


if __name__ == "__main__":
    unittest.main()
