# Install and use SIMTHO-MCP

SIMTHO-MCP runs locally and accesses Beth Mardutho's public SIMTHO interface on demand. No API key, account or corpus download is required for the currently verified routes. The corpus is live; offline mode supports status, corpus information, query previews and lookups in a SEDRA release you downloaded.

## Install from PyPI (recommended)

Install [uv](https://docs.astral.sh/uv/), then:

    uvx simtho-mcp --version

The PyPI wheels contain the native executable only. No Python code runs and no Rust toolchain is needed. Wheels exist for Linux x86_64 (manylinux), macOS Apple Silicon and Intel, and Windows x86_64. On other platforms pip/uv builds from the sdist, which needs stable Rust.

MCP client configuration with uvx and an explicit live opt-in:

    {
      "mcpServers": {
        "simtho": {
          "command": "uvx",
          "args": ["simtho-mcp==0.2.0", "--live"]
        }
      }
    }

To look words up in SEDRA without the network, download and unpack a [SEDRA release](https://sedra.bethmardutho.org/pages/downloads.html) and add `"--sedra-data", "/absolute/path/to/sedra-release"` to `args`. The [README](../README.md#local-sedra-release-no-network) describes the files it needs. The live SEDRA tools need `--live` only.

## Source installation

Install stable Rust from https://rustup.rs/ and clone this repository. Check out the reviewed release or commit you intend to use, then run:

    cargo install --locked --path .
    simtho-mcp --version

Cargo normally installs under ~/.cargo/bin (Unix) or %USERPROFILE%\.cargo\bin (Windows). Use the actual absolute executable path in your MCP client. A released version can also be installed with `cargo install --locked simtho-mcp` once it is on crates.io.

## Native archives

Each GitHub release attaches native zip archives with SHA-256 files, built from the same executables as the PyPI wheels. The release-candidate workflow builds the same archives on Linux x86_64, macOS arm64 and Intel x86_64, and Windows x86_64. Download the matching artifact from a successful GitHub Actions run (or an approved release when available), extract the archive and verify SHA-256 against its .sha256 file. On Unix, mark the binary executable if extraction did not preserve permissions:

    chmod +x simtho-mcp
    ./simtho-mcp --version

For Intel Macs select x86_64-apple-darwin; for Apple Silicon select aarch64-apple-darwin. Check your architecture with uname -m. The native Intel candidate is tested on macOS 15; older macOS compatibility is not yet verified. The 15-tool candidate at `8ac346b` passed all four native builds and extracted-archive smoke tests in [run 47896212332](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212332) (artifacts have limited retention). Select the matching archive in the run's Artifacts section. See release-readiness.md for integration gates. On Windows use simtho-mcp.exe. On macOS, local Gatekeeper policy may require a trusted source build; these candidate archives are not signed or notarized. Do not bypass platform security warnings without verifying provenance. These are native candidate builds, not a guarantee of compatibility with every OS version. The integration workflow additionally verifies the archive checksum and exact contents and runs offline MCP smoke on the extracted executable before upload.

## Configure an MCP client

Use stdio and an explicit live opt-in. Example configuration (adapt to your client's syntax):

    {
      "mcpServers": {
        "simtho": {
          "command": "/absolute/path/to/simtho-mcp",
          "args": ["--live"]
        }
      }
    }

Windows JSON paths must escape backslashes, for example "C:\\Users\\you\\.cargo\\bin\\simtho-mcp.exe".

Use one server process for live research, not multiple parallel clients. With no arguments the default is offline; --offline overrides the two legacy environment flags. --help and --version print information and exit without starting the server. Legacy configuration with both SIMTHO_ENABLE_LIVE=1 and SIMTHO_ACCESS_POLICY_REVIEWED=1 still works.

## First research queries

1. Ask for the corpus version and tool limitations (simtho_corpus_info).
2. Ask to find attestations of ܐܣܛܠܐ using literal lemma search. The tool call is simtho_search with {"text":"ܐܣܛܠܐ","kind":"lemma","page_size":3}.
3. Ask to verify one hit's edition and page. The assistant should pass that hit's corpus, token_position and document_id to simtho_hit_metadata.
4. Ask for surrounding context only when necessary, using that hit's corpus, token_position and hit_length. Context windows do not establish document boundaries.
5. Ask for the original IIIF link and distinguish the provider's metadata from a checked printed edition.

For phrases, reduced_phrase searches adjacent reduced forms; phrase searches exact written forms. Include lexical attributes to inspect provider-rendered annotations without treating them as contextually resolved analyses. For a returned zero, distinguish the exact search and scope from absence throughout Syriac literature.

## Limits and troubleshooting

At most six request starts per minute in total per live process, one in flight. If a call is throttled, do not retry automatically; a human can initiate another selective query after the interval. Upstream refusal or overload stops that process's live access. Do not circumvent it. Startup, help, version and ordinary CI never query SIMTHO. Do not harvest, mirror or redistribute the corpus. See upstream.md and live-validation.md.

If the client cannot launch the executable, check the absolute path and permissions and run --version from a terminal. If tools report live_disabled, check the launch arguments. If a provider response cannot be validated, treat it as an error, not evidence of no attestations.
