"""Run with Playwright and Chromium against a disposable, empty MockCord."""

from playwright.sync_api import sync_playwright

ORIGIN = "http://127.0.0.1:18081"


def check(page):
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_default_timeout(4000)
    page.goto(ORIGIN)
    page.click("#gear")
    remote = "https://themes.example/test.css"
    requests = []
    page.on("request", lambda req: requests.append(req.url) if req.url.startswith("https:") else None)
    page.route(remote, lambda route: route.fulfill(
        headers={"Access-Control-Allow-Origin": "*"}, content_type="text/css",
        body="""@import 'https://themes.example/import.css';
        body { display:none; --bg-4: #121212; --bg-3: url(https://themes.example/leak);
               --purple-3: #a190ff; --accent-3: var(--purple-3); }""",
    ))
    page.fill("#themeUrl", remote)
    page.click("#apply")
    page.wait_for_selector("#themeState:text('Applied 2 theme variables.')")
    page.reload()
    assert page.evaluate("getComputedStyle(document.body).backgroundColor") == "rgb(18, 18, 18)"
    page.click("#gear")
    page.fill("#themeUrl", "http://127.0.0.1:18081/health")
    page.click("#apply")
    page.wait_for_selector("#themeState:text('HTTPS')")
    assert requests == [remote]
    page.click("#resetTheme")
    page.click("#done")
    page.reload()
    assert page.evaluate("getComputedStyle(document.body).backgroundColor") == "rgb(5, 6, 11)"
    page.click("#home")
    page.fill("#query", "Guest")
    assert page.locator("#list button").count() == 1
    page.click("#shortcuts div button")
    assert page.is_visible("#feed")
    page.fill("form input", "test message")
    page.click("form button")
    page.wait_for_selector("article")
    page.fill("#find", "absent")
    assert not page.is_visible("article")
    page.fill("#find", "")
    assert page.is_visible("article")
    page.click("#guildSettings")
    page.fill("#serverName", "Studio")
    page.fill("#serverDescription", "Demo server")
    page.click("#saveGuild")
    page.wait_for_selector("#guildName:text('Studio')")
    assert not page.locator(".votes button").count()
    page.hover("article")
    page.click(".messageTools [title='Add reaction']")
    page.click("#assets button[title=thumbsup]")
    page.wait_for_selector("button:text('👍 1')")
    page.click("button[title='Toggle 👍']")
    page.wait_for_selector("button:text('👍 1')", state="detached")
    page.hover("article")
    page.keyboard.down("Shift")
    assert page.locator(".messageTools [title='Copy message ID']").inner_text() == "ID"
    page.click(".messageTools [title='Reply']")
    page.keyboard.up("Shift")
    page.fill("form input", "*Hello* __world__")
    page.click("form button")
    page.wait_for_selector(".quote:text('test message')")
    assert page.locator("article em").text_content() == "Hello"
    assert page.locator("article u").text_content() == "world"
    page.click("#createIdentity")
    page.click("#cancelIdentity")
    page.hover("#emoji")
    assert page.inner_text("#emoji").strip()
    page.click("#self")
    page.click("#setPresence")
    page.click("#presenceMenu [data-status=idle]")
    page.wait_for_selector("#self[data-status=idle]")
    page.click("#self")
    page.click("#openProfile")
    page.fill("#displayName", "Alice")
    page.fill("#bio", "First line\n<test>")
    page.set_input_files("#file", {
        "name": "avatar.png", "mimeType": "image/png",
        "buffer": __import__("base64").b64decode(
            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
        ),
    })
    page.wait_for_selector("#preview img")
    page.click("#save")
    page.wait_for_selector("#self img")
    page.wait_for_selector("article b:text('Alice')")
    page.click("#home")
    page.fill("#query", "Alice")
    assert page.locator("#list p").text_content() == "First line\n<test>"
    page.click("#list button")
    page.click("#remove")
    page.click("#save")
    page.wait_for_selector("#self span.avatar")
    page.click("#guild")
    page.click("#scenarioLink")
    page.wait_for_selector("#sample")
    page.click("#hide")
    def create(selector, name):
        page.click(selector)
        page.fill("#newName", name)
        page.click("#saveCreate")
        page.wait_for_selector("#createDialog", state="hidden")

    create("#newGuild", "Rehearsal")
    page.wait_for_selector("#channel:text('No text channels')")
    assert page.is_disabled("form input")
    create("#newChannel", "green-room")
    page.wait_for_selector("#channel:text('green-room')")
    assert page.is_enabled("form input")
    create("#newVoice", "Podcast")
    assert page.locator("#voices button").all_text_contents() == ["Podcast"]
    page.click("#guildSettings")
    page.fill("#boostCount", "7")
    page.click("#saveGuild")
    page.wait_for_selector("#guildName:text('Level 2')")
    page.click("#guild")
    page.wait_for_selector("#channel:text('general')")
    assert "Podcast" not in page.locator("#voices button").all_text_contents()
    page.click("#prev")
    page.wait_for_selector("#channel:text('green-room')")
    page.click("#nextPage")
    page.wait_for_selector("#channel:text('general')")
    for kind in ("emoji", "stickers"):
        page.click("#" + kind)
        page.click("#uploadAsset")
        page.set_input_files("#assetFile", {
            "name": "rocket.png", "mimeType": "image/png",
            "buffer": __import__("base64").b64decode(
                "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
            ),
        })
        page.click("#saveAsset")
        page.click("#assets button[title=rocket]")
        if kind == "emoji":
            page.press("form input", "Enter")
            page.wait_for_selector("article .smallEmoji")
    page.wait_for_selector(".stickerImage")
    page.click("#createIdentity")
    page.click("#newuser")
    page.fill("#name", "Moderator")
    page.click("#save")
    page.click("#self")
    page.click("#switchUser")
    page.click("#accountList button:text('Moderator')")
    page.wait_for_selector("#self strong:text('Moderator')")
    page.set_viewport_size({"width": 390, "height": 800})
    assert page.evaluate("document.documentElement.scrollWidth") == 390
    assert page.locator("footer").bounding_box()["y"] < 10
    page.click("#toggle")
    page.click("#eventsTab")
    page.wait_for_selector("#log")
    page.click("#hide")
    assert not errors, errors


if __name__ == "__main__":
    import shutil

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=shutil.which("chromium"))
        check(browser.new_page())
        browser.close()
