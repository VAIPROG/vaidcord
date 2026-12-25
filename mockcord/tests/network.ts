import { withNetwork } from "../../vaidcord-ts/index";
import { socksTransport } from "../../vaidcord-ts/socks";
await withNetwork({
  shadowsocks: process.env.VAIDCORD_TEST_ENCRYPTED,
  hosts: {"fixture.example.net": "192.0.2.55"},
}, async proxyUrl => {
  const send = socksTransport(new URL(proxyUrl));
  const response = await send("http://fixture.example.net:8080/api/v10/oauth2/applications/@me", {});
  if ((await response.json()).id !== "55") throw Error("Unexpected encrypted reply");
});
