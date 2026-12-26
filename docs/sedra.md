# Using SEDRA

[SEDRA](https://sedra.bethmardutho.org/) is a Syriac lexical database, edited by George A. Kiraz and James Bennett, Beth Mardutho: The Syriac Institute. Its data is under [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/): credit it, and do not use it commercially.

## Look up a word online

This works as soon as SIMTHO-MCP is [installed](../README.md#get-started) with `--live`.

> What does ܡܠܟܐ mean according to SEDRA?

You can type the word with or without vowels. SEDRA returns every entry that matches: for ܡܠܟܐ, four word forms that belong to two dictionary entries. The answer has the meanings, the grammar and an ID for each entry. SIMTHO-MCP does not choose between them.

A SEDRA ID and a position in SIMTHO are unrelated numbers. The same spelling connects a dictionary entry and a passage, but it does not prove that the passage uses that entry.

## Look up words without the internet

SEDRA asks people who need many lookups to download its data instead. SIMTHO-MCP can search such a copy at once, with no waiting between lookups.

1. Download a release from [SEDRA's downloads page](https://sedra.bethmardutho.org/pages/downloads.html) and unpack it into a folder of its own. The simplest way is the zip file with everything. If you download single files, you need `words.jsonl.gz`, `lexemes.jsonl.gz` and the release's `README.md`, `release.json` or `latest.json`. Add `glosses.jsonl.gz` for meanings, and the other tables for roots, etymologies and the names of grammatical codes.
2. Add the folder to the settings of your assistant, then restart it:

   ```json
   {
     "mcpServers": {
       "simtho": {
         "command": "uvx",
         "args": ["simtho-mcp@0.5.0", "--live", "--sedra-data", "/full/path/to/sedra-release"]
       }
     }
   }
   ```

3. Ask, for example:
   - "Find ܡܠܟܐ in my local copy of SEDRA. What does it mean?"
   - "Which words in SEDRA mean 'robe'?"
   - "Which words does SEDRA list under the root ܡܠܟ?"

At the first lookup SIMTHO-MCP checks that the files are complete and unchanged, and refuses them if not. Loading takes about two seconds and 230 MB of memory.

**What to expect.** Each meaning comes with its language and the dictionary SEDRA took it from. About 25,000 of the 35,900 entries have an English meaning. Fewer than half name a part of speech, and one in five names a root. A search by meaning finds whole words as SEDRA wrote them: "king" does not find "kings".

## Find the SEDRA entry for a CAL entry

If you also use [CAL-MCP](https://github.com/alexsosn/CAL-MCP), ask: "Which SEDRA entries could match this CAL entry?" The answer lists suggestions with the reasons for each. [Working with CAL-MCP](interoperability.md#how-good-are-the-suggestions) says how far to trust them.

For the options of each tool, see the [tool reference](tools.md#sedra).
