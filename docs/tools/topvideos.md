# Top 5 Videos

**GUI:** Studio > Create > *Top 5 videos* · **Python:** `workflows/topvideos/make_top5.py` ·
**Helpers:** `workflows/topvideos/soundtrack.py`, `fluent_emoji.py` ·
**Models:** vision LLM (local fallback `qwen3-vl:4b`) · **Env:** Telegram credentials

Read today's posts from Telegram channels, rate the short videos with the vision LLM, and render
an animated Top-5 countdown MP4: title cards, ranked clips with a blurred fill background, rank
badges, normalized audio, a subscribe prompt half-way, and a loop that flows #1 into #5.

## Inputs / outputs

- Inputs: channels (`--channel` or `topvideos/channels.txt`), a logged-in Telegram session
  (`topvideos/telegram.session`), and the LLM.
- Output folder: default `topvideos/out`.
- Outputs: `top5_<topic>_<date>.mp4`, a `.txt` description and `_thumbnail.jpg`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--topic` | `auto` | `auto`, `funny` or `cute` |
| `--subject` | any | only clips about this, e.g. `animals`, `cats` |
| `--channel` | repeatable | channel id/@name, overrides `channels.txt` |
| `--login` | `qr` | Telegram login `qr` or `code` |
| `--hours` | since midnight | look-back window instead |
| `--count` | `5` | places in the ranking |
| `--max-candidates` | `25` | download/rate at most this many |
| `--scan-limit` | `300` | posts read per channel |
| `--min-duration`, `--max-duration`, `--max-mb` | `3`, `180`, `150` | clip filters |
| `--clip-seconds`, `--card-seconds` | `10`, `1.2` | render timings |
| `--min-wholesome` | `6` | score floor |
| `--intro`, `--intro-seconds` | off, `3` | intro card |
| `--format` | `vertical` | `vertical` or `landscape` |
| `--lang` | `English` | title language |
| `--headline` | auto | own intro text |
| `--title-bar` | off | show the title on the clips |
| `--audio` | `music` | `music`, `original` or `none` |
| `--batch` | `1` | number of videos to render |
| `--no-subscribe` | off | no subscribe prompt |
| `--nvenc` | off | GPU encode (NVIDIA driver >= 570) |
| `--cached-only` | off | reuse downloads only |
| `--keep-work` | off | keep intermediate cards/clips |
| `--out` | `topvideos/out` | output folder |

Telegram setup: create an app at https://my.telegram.org, put `TELEGRAM_API_ID`/`TELEGRAM_API_HASH`
(and `TELEGRAM_PASSWORD`) into `.env`. The first run shows a QR code or asks for a code in a
console window; the session file stays private.

The GUI form exposes the same fields and runs the Python script.
