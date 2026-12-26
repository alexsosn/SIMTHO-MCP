# SIMTHO-MCP

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25633023.svg)](https://doi.org/10.5281/zenodo.25633023)

SIMTHO-MCP lets your AI assistant search [SIMTHO: The Syriac Thesaurus](https://simtho.bethmardutho.org/), a corpus of Syriac texts with more than 26 million tokens (words and punctuation), and [SEDRA](https://sedra.bethmardutho.org/), a Syriac lexical database. Ask in plain language where a word occurs, in which authors or genres, what stands next to it, or what it means. The assistant gets the answer from the source and can tell you the corpus version, the work and the printed edition, so you can check it and cite it.

SIMTHO-MCP is a [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) server: a small program that runs on your computer and that AI assistants such as Claude Desktop, Claude Code, Codex or Cursor can use. It is an independent project. Beth Mardutho: The Syriac Institute, which runs SIMTHO and SEDRA, is not affiliated with it and does not endorse it.

## Questions to try

- "Where does the lemma ܐܣܛܠܐ ('robe') occur in SIMTHO? Show me three examples."
- "Which edition is the first example from? Show me more of the text around it."
- "How is ܐܣܛܠܐ distributed across genres in SIMTHO?"
- "Which words are typical neighbours of ܐܣܛܠܐ?"
- "Which spellings in SIMTHO begin with ܐܣܛܠ?"
- "Which works by Narsai are in SIMTHO?"
- "What does ܡܠܟܐ mean according to SEDRA?"
- "Which Syriac words in SEDRA mean 'robe'?" (with [your own copy of SEDRA](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/sedra.md#look-up-words-without-the-internet))

## Get started

You need an internet connection. You don't need an account, an API key or any programming.

**1. Install uv**, a small tool that downloads and starts SIMTHO-MCP for you. Follow [its installation page](https://docs.astral.sh/uv/getting-started/installation/), then open a new terminal window and check that this prints `simtho-mcp 0.5.0`:

```bash
uvx simtho-mcp@0.5.0 --version
```

**2. Add SIMTHO-MCP to your assistant.**

- Claude Code: `claude mcp add --scope user simtho -- uvx simtho-mcp@0.5.0 --live`
- Codex: `codex mcp add simtho -- uvx simtho-mcp@0.5.0 --live`
- Claude Desktop, Cursor and other apps configured with JSON: add this to the app's MCP settings file.

  ```json
  {
    "mcpServers": {
      "simtho": {
        "command": "uvx",
        "args": ["simtho-mcp@0.5.0", "--live"]
      }
    }
  }
  ```

`--live` allows searches in SIMTHO and SEDRA. Without it the program stays offline and cannot search.

**3. Restart your assistant and ask a question** from the list above. It will ask for permission the first time it uses a tool.

Something not working? See [Installation and troubleshooting](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/installation.md). You can also ask your assistant: "Read https://github.com/alexsosn/SIMTHO-MCP and help me set up SIMTHO-MCP for my app and operating system."

## What you can do

You don't need to know the tool names: your assistant picks the right ones. They are listed so that you recognise them when it asks for permission.

| You want to | Tools |
| --- | --- |
| Find a word, a lemma or a phrase and see it in context | `simtho_search`, `simtho_search_cql` |
| Read more of the text around an example | `simtho_get_context` |
| See the author, work and edition of an example | `simtho_hit_metadata` |
| Count a word by author, genre, period or work | `simtho_frequency` |
| Find a word's typical neighbours | `simtho_collocations` |
| List spellings that share a beginning or an ending | `simtho_wordlist` |
| Find works by author, title, genre or period | `simtho_list_documents`, `simtho_metadata_values` |
| Compare versions of the corpus | `simtho_keywords`, `simtho_list_corpora`, `simtho_live_corpus_info` |
| Look up a Syriac word and its meanings in SEDRA | `sedra_lookup_word`, `sedra_get_lexeme`, `sedra_get_root` |
| Look up words, meanings and roots in your own copy of SEDRA, without the internet | `sedra_local_search`, `sedra_local_get` |
| Find the SEDRA entry for an entry of the Comprehensive Aramaic Lexicon | `sedra_match_cal_entry` |
| Check a query or the program's state, without a search | `simtho_preview_query`, `simtho_corpus_info`, `simtho_status`, `simtho_live_status` |

Working with other Aramaic dialects too? [CAL-MCP](https://github.com/alexsosn/CAL-MCP) does the same for the Comprehensive Aramaic Lexicon, and the two [work together](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/interoperability.md).

## Good to know

- **Searches are paced.** SIMTHO-MCP sends at most one request every ten seconds, so a question with several steps takes a minute or so. If the assistant asks too soon, it gets a message to wait.
- **You see a few examples at a time.** An answer gives the total and one page of examples. Ask for the next page if you need more.
- **Not found is not the same as never used.** A zero applies to that spelling, that type of search and that version of the corpus.
- **Lemmas and parts of speech come from the corpus.** They have not been checked for words with the same spelling. Read the examples before you rely on a count.
- **Check the edition before you cite.** A scan number is not a printed page number.

[Reading the results](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/reading-results.md) explains each of these.

## Documentation

- [First steps](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/getting-started.md): a worked example, from a word to a citation.
- [Reading the results](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/reading-results.md): what counts, zeros, lemmas and references mean.
- [Using SEDRA](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/sedra.md): meanings, and lookups without the internet.
- [Tool reference](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/tools.md): every tool and option.
- [All pages](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/index.md), including those for developers.

## Cite

If SIMTHO-MCP helped your research, cite the software with the DOI above or GitHub's "Cite this repository" button. Cite SIMTHO, SEDRA and the printed editions separately: they are the source of the data. See [how to cite](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/reading-results.md#how-to-cite).

## Contributing and license

Questions and bug reports are welcome in [GitHub issues](https://github.com/alexsosn/SIMTHO-MCP/issues). To work on the code, start with [Development](https://github.com/alexsosn/SIMTHO-MCP/blob/main/docs/development.md).

The code and documentation are under the MIT License. The license does not cover SIMTHO's texts, their editions or SEDRA's data (CC BY-NC 4.0). The program contains none of them. The repository also has a small [table of CAL and SEDRA entries](https://github.com/alexsosn/SIMTHO-MCP/blob/main/data/README.md) with its own terms.
