import { socks5Proxy } from "../../vaidcord-ts/network";
import { socksTransport } from "../../vaidcord-ts/socks";
for (const [scheme, host] of [["socks4://", "127.0.0.1"], ["socks4a://", "fixture.invalid"], ["socks5", "fixture.invalid"]]) {
  const send = socksTransport(new URL(scheme === "socks5" ? socks5Proxy("127.0.0.1",Number(process.env.VAIDCORD_TEST_SOCKS_PORT),"test","p@:/") : scheme + "127.0.0.1:" + process.env.VAIDCORD_TEST_SOCKS_PORT));
  const res = await send("http://" + host + ":8080/api/v10/oauth2/applications/@me", {method: "GET"});
  if ((await res.json()).id !== "42") throw Error("unexpected response");
}
const send = socksTransport(new URL("socks4://127.0.0.1:" + process.env.VAIDCORD_TEST_SOCKS_PORT));
const blocked = "http://127.0.0.1:" + process.env.VAIDCORD_TEST_BLOCKED;
if (await send(blocked, {}).then(() => true, () => false)) throw Error("Rejected CONNECT succeeded");
