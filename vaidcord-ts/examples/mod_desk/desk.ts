export class Desk {
  private next = 0;
  private open = new Map<string, string>();

  reply(user: string, text: string): string {
    const [command, ...words] = text.split(" ");
    const arg = words.join(" ");
    if (["!close", "!queue"].includes(command) && user !== "77") return "Staff only";
    if (command === "!queue") return `Open: ${this.open.size}`;
    if (command === "!close") {
      return this.open.delete(arg) ? `Closed #${arg}` : "No such open case";
    }
    if (command !== "!report" || !["spam", "abuse"].includes(arg)) {
      return "Use !report spam or !report abuse";
    }
    for (const [id, owner] of this.open) {
      if (owner === user) return `Already open #${id}`;
    }
    const id = String(++this.next);
    this.open.set(id, user);
    return `Opened #${id} (${arg})`;
  }
}
