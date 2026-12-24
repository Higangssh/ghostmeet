"""Local-only posture.

The backend serves meeting transcripts with no authentication, so the only thing
keeping them private is who can reach it. Binding every interface and echoing any
Origin put that on the network for anyone nearby.
"""
from __future__ import annotations

import pytest
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

from backend import app as app_module


@pytest.fixture
def client(monkeypatch, tmp_path):
    monkeypatch.setattr(app_module, "RECORDINGS_DIR", tmp_path)
    monkeypatch.setattr(app_module, "DB_PATH", tmp_path / "ghostmeet.db")
    with TestClient(app_module.app) as c:
        yield c


def test_default_bind_address_is_loopback(monkeypatch):
    """Regression: the default was 0.0.0.0, which exposed transcripts to the LAN."""
    monkeypatch.delenv("GHOSTMEET_HOST", raising=False)

    assert app_module.default_host() == "127.0.0.1"


def test_bind_address_can_still_be_overridden(monkeypatch):
    """Deliberate exposure stays possible, it just is not the default."""
    monkeypatch.setenv("GHOSTMEET_HOST", "0.0.0.0")

    assert app_module.default_host() == "0.0.0.0"


def test_the_extension_origin_is_allowed(client):
    origin = "chrome-extension://abcdefghijklmnopabcdefghijklmnop"

    response = client.get("/api/health", headers={"Origin": origin})

    assert response.headers.get("access-control-allow-origin") == origin


def test_a_website_origin_is_not_allowed(client):
    """Regression: allow_origins=["*"] let any page a user visited read their meetings."""
    response = client.get(
        "/api/health", headers={"Origin": "https://evil.example"}
    )

    assert "access-control-allow-origin" not in response.headers


def test_preflight_from_a_website_origin_is_refused(client):
    response = client.options(
        "/api/sessions/x/summarize",
        headers={
            "Origin": "https://evil.example",
            "Access-Control-Request-Method": "POST",
        },
    )

    assert "access-control-allow-origin" not in response.headers


def test_preflight_from_the_extension_is_accepted(client):
    origin = "chrome-extension://abcdefghijklmnopabcdefghijklmnop"

    response = client.options(
        "/api/sessions/x/summarize",
        headers={"Origin": origin, "Access-Control-Request-Method": "POST"},
    )

    assert response.headers.get("access-control-allow-origin") == origin


def test_a_local_dashboard_origin_is_allowed(client):
    """Leaves room for a local web UI without reopening the door to the internet."""
    response = client.get(
        "/api/health", headers={"Origin": "http://127.0.0.1:8877"}
    )

    assert response.headers.get("access-control-allow-origin") == "http://127.0.0.1:8877"


# CORS does not cover WebSockets: a browser opens one to any address and leaves the
# Origin check to the server.

EXTENSION = "chrome-extension://abcdefghijklmnopabcdefghijklmnop"


def _refused(client, url, origin=None):
    headers = {"Origin": origin} if origin else {}
    try:
        with client.websocket_connect(url, headers=headers) as ws:
            ws.send_text("stop")
            return False
    except WebSocketDisconnect as closed:
        assert closed.code == 1008
        return True


@pytest.mark.parametrize("url", ["/ws/audio?session=ok", "/ws/transcript/ok"])
@pytest.mark.parametrize(
    "origin",
    [
        "https://evil.example",
        "http://127.0.0.1.evil.example",
        "http://localhost:8877.evil.example",
        "null",
    ],
)
def test_a_website_cannot_open_a_websocket(client, tmp_path, url, origin):
    """Regression: any page the user visited could write recordings and read captions."""
    assert _refused(client, url, origin)
    assert not (tmp_path / "ok.webm").exists()
    assert "ok" not in app_module.transcript_subscribers


@pytest.mark.parametrize("url", ["/ws/audio?session=ok", "/ws/transcript/ok"])
@pytest.mark.parametrize("origin", [EXTENSION, "http://127.0.0.1:8877", None])
def test_the_extension_and_local_tools_can_open_a_websocket(client, url, origin):
    """No Origin means it is not a browser page; scripts on this machine keep working."""
    assert not _refused(client, url, origin)


@pytest.mark.parametrize(
    "session", ["../victim", "{outside}/victim", "a/../../victim", "..", ".", "a\\b", "a%00b", "a%0A"]
)
def test_a_session_id_cannot_leave_the_recordings_folder(client, monkeypatch, tmp_path, session):
    """Regression: the id went into the file path as sent, so ../ and absolute paths
    deleted .pcm files and overwrote .webm files anywhere the backend could write."""
    recordings = tmp_path / "inside"
    recordings.mkdir()
    monkeypatch.setattr(app_module, "RECORDINGS_DIR", recordings)
    victims = [tmp_path / "victim.pcm", tmp_path / "victim.webm"]
    for victim in victims:
        victim.write_bytes(b"keep")

    url = "/ws/audio?session=" + session.replace("{outside}", str(tmp_path))
    assert _refused(client, url)

    assert [victim.read_bytes() for victim in victims] == [b"keep", b"keep"]
    assert list(recordings.iterdir()) == []


def test_the_session_ids_the_extension_makes_are_accepted(client):
    assert not _refused(client, "/ws/audio?session=20260102-030405", EXTENSION)
