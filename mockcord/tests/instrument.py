"""Run each recorder unchanged, optionally collecting native SDK coverage."""
import os


def instrument(sdk, cmd, suite):
    focus = os.getenv("VAIDCORD_COVER_SDK")
    if focus and sdk != focus:
        return None
    if sdk == "rust" and focus == sdk:
        mode = ["run"] if cmd[1] == "run" else []
        return ["cargo", "llvm-cov", *mode, "--no-report", "--all-features", *cmd[2:]]
    if sdk == "go" and (dest := os.getenv("VAIDCORD_GO_COVER")):
        flags = ["-count=1", "-tags=voice", "-covermode=atomic", "-coverpkg=github.com/VAIPROG/vaidcord/vaidcord-go",
                 f"-coverprofile={dest}/{suite}.cover"]
        return ["go", "test", *flags, *cmd[2:]]
    return cmd
