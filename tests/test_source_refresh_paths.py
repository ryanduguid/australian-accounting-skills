# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Source sweep paths the scenario tests in test_source_refresh.py do not reach."""

from __future__ import annotations

import http.client
import json
import os
import socket
import ssl
import struct
import sys
import tempfile
import threading
import time
import unittest
import urllib.error
import urllib.request
from contextlib import redirect_stdout
from email.message import Message
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from io import StringIO
from pathlib import Path
from unittest import mock
from urllib.parse import urldefrag

REPOSITORY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPOSITORY / "scripts"))

import source_refresh  # noqa: E402

UNCHANGED_DIGEST = "a" * 64


def fetched(**overrides: object) -> source_refresh.Fetched:
    values: dict[str, object] = {
        "status": 200, "final_url": "https://example.test/page", "digest": UNCHANGED_DIGEST,
        "kind": source_refresh.HTML_KIND, "content_type": "text/html", "last_modified": "",
        "error": "",
    }
    values.update(overrides)
    return source_refresh.Fetched(**values)  # type: ignore[arg-type]


class SkillsTree(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.skills = Path(temporary.name) / "skills"
        self.skill = self.skills / "example-skill"
        self.skill.mkdir(parents=True)
        (self.skill / "SKILL.md").write_text("# Example", encoding="utf-8")

    def index(self, sources: object, skill: str = "example-skill") -> Path:
        path = self.skill / "sources.json"
        path.write_text(json.dumps({"skill": skill, "sources": sources}), encoding="utf-8")
        return path

    def refresh(self, only_skill: str = "", only_url: str = "") -> source_refresh.Report:
        with mock.patch.object(source_refresh, "fetch", return_value=fetched()):
            return source_refresh.refresh(skills=self.skills, spacing=0, today="2026-10-03",
                                          only_skill=only_skill, only_url=only_url)


class SweepFilterTests(SkillsTree):
    def test_index_files_without_a_source_list_or_with_stray_entries_are_skipped(self) -> None:
        self.index({"not": "a list"})
        self.assertEqual(self.refresh().outcomes, [])
        self.index(["not a record", {"url": "https://example.test/page", "checked_at": "2026-09-08"}])
        self.assertEqual([outcome.url for outcome in self.refresh().outcomes], ["https://example.test/page"])

    def test_filters_and_empty_urls_skip_records(self) -> None:
        self.index([{"url": "https://example.test/page"}, {"url": ""}])
        self.assertEqual(self.refresh(only_skill="other-skill").outcomes, [])
        self.assertEqual(self.refresh(only_url="https://example.test/other").outcomes, [])
        self.assertEqual(len(self.refresh().outcomes), 1)

    def test_distinct_urls_are_spaced(self) -> None:
        self.index([{"url": "https://example.test/a"}, {"url": "https://example.test/b"}])
        with mock.patch.object(source_refresh, "fetch", return_value=fetched()), \
                mock.patch.object(source_refresh.time, "sleep") as sleep:
            source_refresh.refresh(skills=self.skills, spacing=0.5, today="2026-10-03")
        sleep.assert_called_once_with(0.5)

    def test_a_late_manual_review_also_names_a_passed_reverify_date(self) -> None:
        self.index([{
            "url": "https://example.test/page", "checked_at": "2026-01-01",
            "manual_review": {"cadence": "yearly", "next_review": "2026-02-01"},
            "reverify_by": "2026-03-01",
        }])
        detail = self.refresh().outcomes[0].detail
        self.assertIn("Manual review was due 2026-02-01", detail)
        self.assertIn("passed its reverify_by date (2026-03-01)", detail)

    def test_an_index_outside_the_skills_tree_is_refused(self) -> None:
        outside = self.skills.parent / "elsewhere" / "sources.json"
        outside.parent.mkdir()
        outside.write_text("{}", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "resolves outside the skills tree"):
            source_refresh.checked_index(outside, self.skills)


class FetchRetryTests(unittest.TestCase):
    def test_transport_faults_are_retried_then_reported(self) -> None:
        with mock.patch.object(source_refresh.urllib.request, "build_opener") as build, \
                mock.patch.object(source_refresh, "check_public_resolution"), \
                mock.patch.object(source_refresh.time, "sleep") as sleep:
            build.return_value.open.side_effect = OSError("connection reset")
            result = source_refresh.fetch("https://www.ato.gov.au/page", tries=2, delay=0.1)
        self.assertEqual(result.status, 0)
        self.assertEqual(result.error, "OSError: connection reset")
        self.assertEqual(build.return_value.open.call_count, 2)
        sleep.assert_called_once_with(0.1)

    def test_a_timeout_is_reported_without_a_retry(self) -> None:
        """A read timeout, and a connect timeout urllib wraps, each cost one try of 30 seconds."""
        for fault in (TimeoutError("The read operation timed out"),
                      urllib.error.URLError(TimeoutError("timed out"))):
            with self.subTest(fault=fault), \
                    mock.patch.object(source_refresh.urllib.request, "build_opener") as build, \
                    mock.patch.object(source_refresh, "check_public_resolution"), \
                    mock.patch.object(source_refresh.time, "sleep") as sleep:
                build.return_value.open.side_effect = fault
                result = source_refresh.fetch("https://www.ato.gov.au/page", tries=3, delay=0.1)
            self.assertEqual(result.status, 0)
            self.assertEqual(result.error, f"{type(fault).__name__}: {fault}")
            self.assertEqual(build.return_value.open.call_count, 1)
            sleep.assert_not_called()


class UpstreamDateTests(unittest.TestCase):
    def test_an_unreadable_published_date_falls_through_to_the_next_source(self) -> None:
        body = b'<meta property="article:modified_time" content="not a date">'
        self.assertEqual(
            source_refresh.upstream_last_modified(body, "Mon, 01 Sep 2026 00:00:00 GMT",
                                                  "Wed, 03 Sep 2026 00:00:00 GMT"),
            "2026-09-01",
        )


class PreflightPathTests(SkillsTree):
    def preflight(self) -> tuple[str, int]:
        with mock.patch.object(source_refresh, "fetch", return_value=fetched()):
            return source_refresh.preflight("example-skill", skills=self.skills, today="2026-10-03", spacing=0)

    def test_a_skill_without_a_source_index(self) -> None:
        text, code = self.preflight()
        self.assertEqual(code, 1)
        self.assertIn("No source index.", text)

    def test_a_linked_source_index_is_unsupported(self) -> None:
        target = self.skills.parent / "real-sources.json"
        target.write_text(json.dumps({"skill": "example-skill", "sources": []}), encoding="utf-8")
        try:
            os.symlink(target, self.skill / "sources.json")
        except OSError as error:
            self.skipTest(f"file links are unavailable: {error}")
        text, code = self.preflight()
        self.assertEqual(code, 1)
        self.assertIn("Linked source index is unsupported.", text)

    def test_an_unparsable_source_index_is_invalid(self) -> None:
        (self.skill / "sources.json").write_text("{not json", encoding="utf-8")
        text, code = self.preflight()
        self.assertEqual(code, 1)
        self.assertIn("Invalid source index:", text)

    def test_a_sweep_that_loses_records_is_incomplete(self) -> None:
        self.index([{"url": "https://example.test/page", "checked_at": "2026-09-26"}])
        with mock.patch.object(source_refresh, "refresh", return_value=source_refresh.Report()):
            text, code = source_refresh.preflight("example-skill", skills=self.skills, today="2026-10-03")
        self.assertEqual(code, 1)
        self.assertIn("Source inventory changed or was incomplete.", text)

    def test_preflight_command_without_a_report_file_prints_only(self) -> None:
        printed = StringIO()
        with mock.patch.object(source_refresh, "preflight", return_value=("rendered", 0)), \
                redirect_stdout(printed):
            code = source_refresh.main(["--preflight", "--skill", "example-skill"], skills=self.skills)
        self.assertEqual(code, 0)
        self.assertEqual(printed.getvalue(), "rendered\n")


class _MockStats:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.accepts = 0
        self.in_flight = 0
        self.max_in_flight = 0
        self.starts: list[float] = []
        self.finishes: list[float] = []
        self.requests = 0
        self.paths: list[str] = []


class _MockServer(ThreadingHTTPServer):
    allow_reuse_address = True
    daemon_threads = True

    def __init__(self, mode: str, stats: _MockStats, redirect_to: str = "") -> None:
        self.mode = mode
        self.stats = stats
        self.redirect_to = redirect_to
        super().__init__(("127.0.0.1", 0), _MockHandler)

    def get_request(self):
        sock, addr = super().get_request()
        with self.stats.lock:
            self.stats.accepts += 1
        return sock, addr


class _MockHandler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, format, *args):  # noqa: A002
        return

    def do_GET(self) -> None:  # noqa: N802
        server: _MockServer = self.server  # type: ignore[assignment]
        st = server.stats
        with st.lock:
            st.requests += 1
            st.paths.append(self.path)
            st.in_flight += 1
            st.max_in_flight = max(st.max_in_flight, st.in_flight)
            st.starts.append(time.monotonic())
            request_number = st.requests
        try:
            if server.mode == "healthy":
                time.sleep(0.03)
                body = f"<main>ok {self.path}</main>".encode()
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Connection", "keep-alive")
                self.end_headers()
                self.wfile.write(body)
                self.wfile.flush()
            elif server.mode == "slow":
                time.sleep(1.0)
            elif server.mode == "drop":
                self.connection.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 5000\r\n\r\npart")
                self.connection.setsockopt(
                    socket.SOL_SOCKET, socket.SO_LINGER,
                    struct.pack("HH" if sys.platform == "win32" else "ii", 1, 0),
                )
                self.connection.close()
                self.close_connection = True
            elif server.mode == "404":
                self.send_response(404)
                self.send_header("Content-Length", "0")
                self.send_header("Connection", "close")
                self.end_headers()
                self.close_connection = True
            elif server.mode == "redirect":
                self.send_response(302)
                self.send_header("Location", server.redirect_to)
                self.send_header("Content-Length", "0")
                self.send_header("Connection", "keep-alive")
                self.end_headers()
            elif server.mode == "drop_second":
                if request_number == 2:
                    self.connection.setsockopt(
                        socket.SOL_SOCKET, socket.SO_LINGER,
                        struct.pack("HH" if sys.platform == "win32" else "ii", 1, 0),
                    )
                    self.connection.close()
                    self.close_connection = True
                    return
                body = b"<main>ok</main>"
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Connection", "keep-alive")
                self.end_headers()
                self.wfile.write(body)
                self.wfile.flush()
            elif server.mode == "truncated_fin":
                self.connection.sendall(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 50\r\n\r\nshort"
                )
                self.close_connection = True
            elif server.mode == "close_200":
                body = b"ok"
                self.send_response(200)
                self.send_header("Content-Type", "text/plain")
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Connection", "close")
                self.end_headers()
                self.wfile.write(body)
                self.close_connection = True
        except OSError:
            self.close_connection = True
        finally:
            with st.lock:
                st.in_flight -= 1
                st.finishes.append(time.monotonic())


class ConcurrencyAndPoolTests(SkillsTree):
    def _start(self, mode: str, redirect_to: str = "") -> tuple[_MockServer, _MockStats]:
        stats = _MockStats()
        srv = _MockServer(mode, stats, redirect_to=redirect_to)
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        self.addCleanup(srv.server_close)
        self.addCleanup(srv.shutdown)
        return srv, stats

    def test_multi_host_refresh_pools_connections_spaces_per_host_and_preserves_order(self) -> None:
        healthy = [self._start("healthy") for _ in range(3)]
        slow_srv, _ = self._start("slow")
        drop_srv, _ = self._start("drop")
        missing_srv, _ = self._start("404")

        records: list[dict[str, object]] = []
        for idx, (srv, _) in enumerate(healthy):
            port = srv.server_address[1]
            records.append({"title": f"h{idx}-a", "url": f"http://127.0.0.1:{port}/a?q=1"})
            records.append({"title": f"h{idx}-b", "url": f"http://127.0.0.1:{port}/b"})
        records.extend([
            {"title": "slow", "url": f"http://127.0.0.1:{slow_srv.server_address[1]}/s"},
            {"title": "drop", "url": f"http://127.0.0.1:{drop_srv.server_address[1]}/d"},
            {"title": "missing", "url": f"http://127.0.0.1:{missing_srv.server_address[1]}/m"},
        ])
        self.index(records)
        orig_fetch = source_refresh.fetch
        with (
            mock.patch.object(source_refresh, "checked_url", side_effect=lambda u: urldefrag(u).url),
            mock.patch.object(source_refresh, "check_public_resolution"),
            mock.patch.object(source_refresh, "TIMEOUT", 0.3),
            mock.patch.object(
                source_refresh, "fetch", side_effect=lambda u: orig_fetch(u, tries=2, delay=0.01)
            ),
        ):
            report = source_refresh.refresh(skills=self.skills, spacing=0.1, today="2026-12-25")

        self.assertEqual([o.title for o in report.outcomes], [r["title"] for r in records])
        by_title = {o.title: o.outcome for o in report.outcomes}
        self.assertEqual(by_title["slow"], source_refresh.UNREACHABLE)
        self.assertEqual(by_title["drop"], source_refresh.UNREACHABLE)
        self.assertEqual(by_title["missing"], source_refresh.MISSING)
        for idx, (_srv, st) in enumerate(healthy):
            self.assertEqual(by_title[f"h{idx}-a"], source_refresh.BASELINE_REQUIRED)
            self.assertEqual(by_title[f"h{idx}-b"], source_refresh.BASELINE_REQUIRED)
            self.assertEqual(st.accepts, 1)
            self.assertEqual(st.requests, 2)
            self.assertEqual(st.max_in_flight, 1)
            self.assertGreaterEqual(st.starts[1] - st.finishes[0], 0.08)

    def test_pooled_https_connect_stale_reconnect_and_double_close(self) -> None:
        srv, stats = self._start("drop_second")
        url = f"http://127.0.0.1:{srv.server_address[1]}/p"
        with source_refresh._HostConnections() as pool:
            req = urllib.request.Request(url)
            with pool.open(req, timeout=2.0) as resp:
                self.assertEqual(resp.geturl(), url)
                self.assertEqual(resp.read(64), b"<main>ok</main>")
                self.assertEqual(resp.read(64), b"")
                resp.close()
                resp.close()
            # Server resets the reused socket once; pool reconnects transparently.
            with pool.open(req, timeout=2.0) as resp2:
                self.assertEqual(resp2.read(64), b"<main>ok</main>")
                self.assertEqual(resp2.read(64), b"")
        self.assertEqual(stats.requests, 3)

        with mock.patch.object(http.client, "HTTPSConnection") as https_cls:
            pool = source_refresh._HostConnections()
            conn = pool._connect(("https", "www.ato.gov.au", 443), 5.0)
            self.assertIs(conn, https_cls.return_value)
            https_cls.assert_called_once_with("www.ato.gov.au", 443, timeout=5.0, context=pool._ssl)

    def test_pooled_fresh_connection_error_raises_without_retry(self) -> None:
        with source_refresh._HostConnections() as pool:
            bad = mock.Mock(sock=None)
            bad.request.side_effect = ConnectionResetError("reset")
            with mock.patch.object(pool, "_connect", return_value=bad) as connect:
                with self.assertRaises(ConnectionResetError):
                    pool.open(urllib.request.Request("https://www.ato.gov.au/x"), timeout=1.0)
            connect.assert_called_once()
            bad.close.assert_called_once()

    def test_interpret_response_parses_html_once_and_decodes_plain_text(self) -> None:
        class _Resp:
            status = 200

            def __init__(self, body: bytes, ctype: str) -> None:
                self._body = body
                self._pos = 0
                self.headers = Message()
                self.headers["Content-Type"] = ctype

            def geturl(self) -> str:
                return "https://www.ato.gov.au/page"

            def read(self, n: int = -1) -> bytes:
                chunk = self._body[self._pos:] if n < 0 else self._body[self._pos:self._pos + n]
                self._pos += len(chunk)
                return chunk

            def __enter__(self):
                return self

            def __exit__(self, *exc):
                return False

        self.assertEqual(
            source_refresh.body_digest(b"<main>Hello</main>", "text/html", "utf-8"),
            (source_refresh.content_digest("Hello"), source_refresh.HTML_KIND),
        )
        orig_parsed = source_refresh._parsed
        with mock.patch.object(source_refresh, "_parsed", side_effect=orig_parsed) as parsed:
            html_res = source_refresh._interpret_response(
                _Resp(b"<main>Hello</main>", "text/html; charset=utf-8"),
                "https://www.ato.gov.au/page",
                include_text=True,
            )
        parsed.assert_called_once()
        self.assertEqual(html_res.text, "Hello")

        plain_res = source_refresh._interpret_response(
            _Resp(b"Plain text", "text/plain; charset=utf-8"),
            "https://www.ato.gov.au/page",
            include_text=True,
        )
        self.assertEqual(plain_res.text, "Plain text")

    def test_refresh_write_classifies_each_record_once(self) -> None:
        self.index([
            {
                "url": "https://example.test/a", "checked_at": "2026-09-08",
                "content_url": "https://example.test/a",
                "content_hash": UNCHANGED_DIGEST, "content_hash_covers": source_refresh.HTML_KIND,
            },
            {
                "url": "https://example.test/b", "checked_at": "2026-09-08",
                "content_url": "https://example.test/b",
                "content_hash": UNCHANGED_DIGEST, "content_hash_covers": source_refresh.HTML_KIND,
            },
        ])
        orig_classify = source_refresh.classify
        with (
            mock.patch.object(source_refresh, "fetch", side_effect=lambda u: fetched(final_url=u)),
            mock.patch.object(source_refresh, "classify", side_effect=orig_classify) as classify,
        ):
            source_refresh.refresh(skills=self.skills, spacing=0, write=True, today="2026-10-03")
        self.assertEqual(classify.call_count, 2)

    def test_refresh_handles_malformed_port_url_without_crashing(self) -> None:
        self.index([
            {"title": "bad", "url": "https://www.ato.gov.au:bad/page"},
            {"title": "good", "url": "https://www.ato.gov.au/ok"},
        ])
        self.assertEqual(source_refresh._host_key("https://www.ato.gov.au:0/p"), ("www.ato.gov.au", 0))
        self.assertEqual(
            source_refresh._host_key("https://www.ato.gov.au:bad/page"),
            ("https://www.ato.gov.au:bad/page", 0),
        )
        orig_fetch = source_refresh.fetch

        def fake_fetch(url: str) -> source_refresh.Fetched:
            if ":bad" in url:
                return orig_fetch(url, tries=1)
            return fetched(final_url=url)

        with mock.patch.object(source_refresh, "fetch", side_effect=fake_fetch):
            report = source_refresh.refresh(skills=self.skills, spacing=0, today="2026-12-25")
        self.assertEqual(
            [(o.title, o.outcome) for o in report.outcomes],
            [("bad", source_refresh.UNREADABLE), ("good", source_refresh.BASELINE_REQUIRED)],
        )

    def test_pooled_retry_closes_replacement_socket_on_timeout_and_overwrites_kept_conn(self) -> None:
        with source_refresh._HostConnections() as pool:
            stale = mock.Mock(sock=None)
            stale.request.side_effect = ConnectionResetError("stale")
            fresh = mock.Mock(sock=None)
            fresh.getresponse.side_effect = TimeoutError("timed out")
            key = ("https", "www.ato.gov.au", 443)
            old_kept = mock.Mock()
            pool.keep(key, old_kept)
            pool.keep(key, stale)
            old_kept.close.assert_called_once()
            with mock.patch.object(pool, "_connect", return_value=fresh):
                with self.assertRaises(TimeoutError):
                    pool.open(urllib.request.Request("https://www.ato.gov.au/x"), timeout=1.0)
            stale.close.assert_called_once()
            fresh.close.assert_called_once()

    def test_truncated_fin_and_connection_close_are_not_pooled_and_trailing_question_kept(self) -> None:
        trunc_srv, trunc_stats = self._start("truncated_fin")
        close_srv, close_stats = self._start("close_200")
        with source_refresh._HostConnections() as pool:
            trunc_url = f"http://127.0.0.1:{trunc_srv.server_address[1]}/page?"
            with pool.open(urllib.request.Request(trunc_url), timeout=2.0) as resp:
                self.assertEqual(resp.read(64), b"short")
                self.assertEqual(resp.read(64), b"")
            self.assertEqual(pool._conns, {})
            self.assertEqual(trunc_stats.paths, ["/page?"])

            close_url = f"http://127.0.0.1:{close_srv.server_address[1]}/c"
            with pool.open(urllib.request.Request(close_url), timeout=2.0) as resp:
                self.assertEqual(resp.read(64), b"ok")
                self.assertEqual(resp.read(64), b"")
            self.assertEqual(pool._conns, {})
            self.assertEqual(close_stats.accepts, 1)

    def test_refresh_write_records_changed_with_supplied_outcome(self) -> None:
        path = self.index([{
            "url": "https://example.test/a", "checked_at": "2026-09-08",
            "content_url": "https://example.test/a",
            "content_hash": UNCHANGED_DIGEST, "content_hash_covers": source_refresh.HTML_KIND,
        }])
        changed_fetch = fetched(final_url="https://example.test/a", digest="b" * 64)
        orig_classify = source_refresh.classify
        with (
            mock.patch.object(source_refresh, "fetch", return_value=changed_fetch),
            mock.patch.object(source_refresh, "classify", side_effect=orig_classify) as classify,
        ):
            report = source_refresh.refresh(skills=self.skills, spacing=0, write=True, today="2026-10-03")
        self.assertEqual(classify.call_count, 1)
        self.assertEqual(report.outcomes[0].outcome, source_refresh.CHANGED)
        saved = json.loads(path.read_text(encoding="utf-8"))["sources"][0]
        self.assertEqual(saved["pending_review"]["content_hash"], "b" * 64)
        self.assertEqual(saved["review_required_since"], "2026-10-03")

    def test_non_2xx_closes_immediately_and_read_zero_does_not_drain(self) -> None:
        srv404, _ = self._start("404")
        srv200, _ = self._start("healthy")
        with source_refresh._HostConnections() as pool:
            url404 = f"http://127.0.0.1:{srv404.server_address[1]}/missing"
            with self.assertRaises(urllib.error.HTTPError) as ctx:
                pool.open(urllib.request.Request(url404), timeout=2.0)
            self.assertEqual(ctx.exception.code, 404)
            self.assertEqual(pool._conns, {})
            self.assertEqual(ctx.exception.read(), b"")
            ctx.exception.close()

            url200 = f"http://127.0.0.1:{srv200.server_address[1]}/ok"
            with pool.open(urllib.request.Request(url200), timeout=2.0) as resp:
                self.assertEqual(resp.read(0), b"")
                self.assertFalse(resp._drained)
                self.assertEqual(resp.read(64), b"<main>ok /ok</main>")
                self.assertEqual(resp.read(64), b"")
                self.assertTrue(resp._drained)

    def test_stale_settimeout_and_ssl_eof_retry_cleanly(self) -> None:
        for exc in (OSError("bad fd"), ssl.SSLEOFError("eof")):
            with source_refresh._HostConnections() as pool:
                key = ("https", "www.ato.gov.au", 443)
                stale = mock.Mock()
                if isinstance(exc, ssl.SSLEOFError):
                    stale.sock = None
                    stale.request.side_effect = exc
                else:
                    stale.sock.settimeout.side_effect = exc
                fresh = mock.Mock(sock=None)
                raw = mock.Mock(status=200, reason="OK", headers=Message(), will_close=True, length=0)
                raw.read.return_value = b""
                fresh.getresponse.return_value = raw
                pool.keep(key, stale)
                with mock.patch.object(pool, "_connect", return_value=fresh):
                    with pool.open(urllib.request.Request("https://www.ato.gov.au/x"), timeout=1.0) as resp:
                        self.assertEqual(resp.read(16), b"")
                stale.close.assert_called_once()

    def test_cross_host_redirect_respects_per_host_in_flight_and_spacing(self) -> None:
        target_srv, target_stats = self._start("healthy")
        t_port = target_srv.server_address[1]
        redir_srv, _ = self._start("redirect", redirect_to=f"http://127.0.0.1:{t_port}/from-redir")
        r_port = redir_srv.server_address[1]
        self.index([
            {"title": "redir", "url": f"http://127.0.0.1:{r_port}/go"},
            {"title": "direct", "url": f"http://127.0.0.1:{t_port}/direct"},
        ])
        orig_fetch = source_refresh.fetch
        with (
            mock.patch.object(source_refresh, "checked_url", side_effect=lambda u: urldefrag(u).url),
            mock.patch.object(source_refresh, "check_public_resolution"),
            mock.patch.object(source_refresh, "fetch", side_effect=lambda u: orig_fetch(u, tries=1)),
        ):
            report = source_refresh.refresh(skills=self.skills, spacing=0.08, today="2026-12-25", max_workers=2)
            clamped = source_refresh.refresh(skills=self.skills, spacing=0, today="2026-12-25", max_workers=0)
        self.assertEqual([o.outcome for o in report.outcomes], [source_refresh.BASELINE_REQUIRED] * 2)
        self.assertEqual([o.outcome for o in clamped.outcomes], [source_refresh.BASELINE_REQUIRED] * 2)
        self.assertEqual(target_stats.requests, 4)
        self.assertEqual(target_stats.max_in_flight, 1)
        self.assertGreaterEqual(target_stats.starts[1] - target_stats.finishes[0], 0.05)


if __name__ == "__main__":
    unittest.main()
