"""Preview user authorization and bot installation without contacting Discord."""

from urllib.parse import parse_qs, urlsplit

from vaidcord.oauth2 import IntegrationType, OAuth2Client, OAuth2Config, OAuth2Scope


def main():
    client = OAuth2Client(
        OAuth2Config(
            client_id="YOUR_CLIENT_ID",
            client_secret="YOUR_CLIENT_SECRET",
            redirect_uri="https://example.com/callback",
        )
    )
    # In an application, keep state in the visitor's session and verify it on return.
    state = client.generate_state()
    login = client.build_authorization_url(
        scope=[OAuth2Scope.IDENTIFY, OAuth2Scope.GUILDS], state=state
    )
    install = client.build_authorization_url(
        scope=[OAuth2Scope.BOT], integration_type=IntegrationType.GUILD_INSTALL
    )
    assert parse_qs(urlsplit(login).query)["state"] == [state]
    assert parse_qs(urlsplit(install).query)["scope"] == ["bot"]
    print("Authorize a user", login)
    print("Install the bot", install)


if __name__ == "__main__":
    main()
