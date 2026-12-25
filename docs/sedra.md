# Using SEDRA

[SEDRA](https://sedra.bethmardutho.org/) is a Syriac lexical database, edited by George A. Kiraz and James Bennett, Beth Mardutho: The Syriac Institute. Its data is under [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/): credit it, and do not use it commercially.

## Look up a word online

This works as soon as SIMTHO-MCP is [installed](../README.md#get-started) with `--live`.

> What does ܡܠܟܐ mean according to SEDRA?

You can type the word with or without vowels. SEDRA returns every entry that matches: for ܡܠܟܐ, four word forms that belong to two dictionary entries. The answer has the meanings, the grammar and an ID for each entry. SIMTHO-MCP does not choose between them.

A SEDRA ID and a position in SIMTHO are unrelated numbers. The same spelling connects a dictionary entry and a passage, but it does not prove that the passage uses that entry.

## Look up words without the internet

SEDRA asks people who need many lookups to download its data instead. SIMTHO-MCP can search such a copy at once, with no waiting between lookups.

1. Download a release from [SEDRA's downloads page](https://sedra.bethmardutho.org/pages/downloads.html) and unpack it into a folder of its own. You need `words.jsonl.gz`, `lexemes.jsonl.gz` and the release's `README.md`, `release.json` or `latest.json`.
2. Add the folder to the settings of your assistant, then restart it:

   ```json
   {
     "mcpServers": {
       "simtho": {
         "command": "uvx",
         "args": ["simtho-mcp@0.2.0", "--live", "--sedra-data", "/full/path/to/sedra-release"]
       }
     }
   }
   ```

3. Ask, for example: "Find ܡܠܟܐ in my local copy of SEDRA."

At the first lookup SIMTHO-MCP checks that the files are complete and unchanged, and refuses them if not. Loading takes about a second and 200 MB of memory.

**The local copy gives no meanings.** SIMTHO-MCP reads only SEDRA's lists of word forms and dictionary entries, where grammar is mostly given as code numbers. For meanings, ask for the entry online.

For the options of each tool, see the [tool reference](tools.md#sedra).
