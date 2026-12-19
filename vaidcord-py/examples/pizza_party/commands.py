from vaidcord import Router

from .logic import respond

router = Router()


@router.command("pizza")
async def handle(message):
    text = message.content.partition(" ")[2].strip()
    answer = respond(message.author.id, text)
    await message.answer(answer, allowed_mentions={"parse": []})
