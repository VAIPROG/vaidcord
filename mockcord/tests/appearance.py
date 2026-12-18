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
    page.click("#scenarioLink")
    page.wait_for_selector("#sample")
    page.click("#hide")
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
