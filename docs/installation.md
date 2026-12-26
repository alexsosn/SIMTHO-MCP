# Installation and troubleshooting

Most people need only the three steps in the [README](../README.md#get-started). This page covers other ways to install, updates and problems.

## If something does not work

| Problem | What to do |
| --- | --- |
| The app cannot find `uvx` | Desktop apps often do not see programs installed in a terminal. Use the full path as the command. `which uvx` (macOS, Linux) or `where.exe uvx` (Windows) prints it |
| The assistant does not know SIMTHO | Restart the app completely, then ask: "Which SIMTHO tools do you have?" |
| `live_disabled` | Add `--live` to the settings and restart the app |
| `local_throttle` | Requests start at least ten seconds apart, and this one came too early. It was not sent. The answer says how long to wait (`retry_after_seconds`) |
| `access_stopped` or `rate_limited` | SIMTHO or SEDRA refused a request, so the program stopped sending any. Do not restart it to get around the refusal: stop for the day. If it happens again, [open an issue](https://github.com/alexsosn/SIMTHO-MCP/issues) |
| `local_data_not_configured`, `invalid_local_data` | See [Using SEDRA without the internet](sedra.md#look-up-words-without-the-internet) |

Use one assistant at a time for SIMTHO: two running copies would send twice as many requests.

On Windows, write each backslash in a JSON path twice: `"C:\\Users\\you\\.local\\bin\\uvx.exe"`.

## Update

Change the version number in your assistant's settings and restart it. The [release notes](index.md#for-researchers) say what is new. Naming a version keeps your setup the same until you decide to change it.

## Other ways to install

Ready-made programs exist for Windows (x86_64), macOS (Apple Silicon and Intel) and Linux (x86_64). In each case below, use the program's full path as the `command` in your assistant's settings and `["--live"]` as the `args`.

- **pip:** `python -m pip install simtho-mcp==0.5.0`. The program itself does not use Python.
- **Zip archive:** download the file for your system from the [release page](https://github.com/alexsosn/SIMTHO-MCP/releases/latest) and compare its SHA-256 with the `.sha256` file next to it. On macOS and Linux you may need `chmod +x simtho-mcp`. The macOS programs are not signed or notarized, so macOS may block one downloaded by a browser; `uvx` is the simpler way. They were tested on macOS 15.
- **From source:** install [Rust](https://rustup.rs/), clone this repository and run `cargo install --locked --path .`

## Options

| Option | Effect |
| --- | --- |
| `--live` | Allow requests to SIMTHO and SEDRA |
| `--offline` | Never send requests. This is the default |
| `--sedra-data FOLDER` | Use a [SEDRA release you downloaded](sedra.md#look-up-words-without-the-internet) |
| `--help`, `--version` | Print information and exit |

Older setups that set both `SIMTHO_ENABLE_LIVE=1` and `SIMTHO_ACCESS_POLICY_REVIEWED=1` instead of `--live` still work.
