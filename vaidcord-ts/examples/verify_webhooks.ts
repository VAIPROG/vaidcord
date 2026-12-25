// Run the four clients through mockcord/tests/webhooks.py with port 18081 free.
// Run with mockcord/tests/webhooks.py.
import { MockCord } from "../index";
const api = new MockCord().api;
await api.rest.fetchWebhook("7");
await api.rest.modifyWebhook("7", {"name": "News"});
const hook = api.webhook("7", "mock-hook").thread("8");
await hook.fetch();
await hook.modify({"name": "News"});
await hook.send("hello");
await hook.getMessage("42");
await hook.edit("42", "updated");
await hook.deleteMessage("42");
await hook.github("push", {"ref": "main"});
await hook.slack({"text": "hello"});
await hook.original();
await hook.editOriginal("updated");
await hook.deleteOriginal();
await hook.delete();
await api.rest.deleteWebhookResource("7");
const ids = await api.getInviteTargetUsers("team");
await api.updateInviteTargetUsers("team", ids);
