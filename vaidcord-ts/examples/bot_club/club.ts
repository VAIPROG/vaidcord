export class Club {
  private scores = new Map<string, number>();
  private loans = new Map<string, string>();
  private votes = new Map<string, string>();
  private tasks = new Map<string, string[]>();

  reply(user: string, text: string): string {
    const [command, ...words] = text.split(" ");
    const arg = words.join(" ");
    switch (command) {
      case "!echo": return arg || "Use !echo TEXT";
      case "!play": {
        if (arg && arg !== "reset") return "Use !play or !play reset";
        const score = arg === "reset" ? 0 : (this.scores.get(user) ?? 0) + 1;
        this.scores.set(user, score);
        return `Score: ${score}`;
      }
      case "!book": return this.book(user, words);
      case "!pizza": {
        if (!["mushroom", "olive"].includes(arg)) return "Use !pizza mushroom or !pizza olive";
        this.votes.set(user, arg);
        const olives = [...this.votes.values()].filter(v => v === "olive").length;
        return `Mushroom ${this.votes.size - olives} • Olive ${olives}`;
      }
      case "!todo": {
        const queue = this.tasks.get(user) ?? [];
        if (arg.startsWith("add ") && arg.slice(4).trim()) queue.push(arg.slice(4));
        else if (arg === "done") queue.shift();
        else return "Use !todo add TASK or !todo done";
        this.tasks.set(user, queue);
        return queue.length ? `Next: ${queue[0]}` : "All done!";
      }
      case "!help": return suggest(arg);
      default: return "Try !echo, !play, !book, !pizza, !todo or !help";
    }
  }

  private book(user: string, [action, ...words]: string[]): string {
    const title = words.join(" ");
    if (action === "borrow" && title.trim()) {
      if (this.loans.has(title)) return "Already checked out";
      this.loans.set(title, user);
      return `Enjoy ${title}`;
    }
    if (action !== "return") return "Use !book borrow TITLE or !book return TITLE";
    if (this.loans.get(title) !== user) return "Not your loan";
    this.loans.delete(title);
    return "Returned";
  }
}

// Recognize one adjacent swap in a short command.
function suggest(word: string): string {
  for (const candidate of ["join", "leave", "count"]) {
    if (word === candidate) return `Try !${candidate}`;
    if (word.length !== candidate.length) continue;
    for (let i = 1; i < word.length; i++) {
      const letters = word.split("");
      [letters[i - 1], letters[i]] = [letters[i], letters[i - 1]];
      if (letters.join("") === candidate) return `Try !${candidate}`;
    }
  }
  return "Try !join, !leave or !count";
}
