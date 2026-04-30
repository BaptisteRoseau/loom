# TODO:

- [ ] Skip null serializatioin when saving/loading config
- [ ] See dirac system prompt
- [X] Providers
- [ ] Terminal UI:
    - [X] Chat
    - [ ] tree for recursive tasks
- [ ] Async main loop -> spawn threads and do tasks asynchronously
- [ ] subagent (everything is a subagent actually)
- [ ] Skills management
    - [ ] List and load skills -> list of directories where to find them
    - [ ] skillset: preload at once a set of skills ?
    - [ ] Search skill (to avoid loading EVERYTHING)
    - [ ] Built-in skills (code navigation, diagnostics, etc..)
- [ ] rtk integration
- [ ] token counter + estimated cost
- [ ] Tools (make their calling multiple aliases since some models have hardcoded tool support that may be incompatbile)
    - [ ] web search (+ opt content extracion instead of raw html + opt include headers)
    - [ ] read
    - [ ] write
    - [ ] lsp
    - [ ] bash
- [ ] Docker sandbox
    - [ ] Minimal
    - [ ] URL/port restrictions
    - [ ] run script
    - [ ] installation script
- [ ] LSP support ?

Bonus: Include tools that make skills based on other tools (ex: openapi to skill, MCP to skill etc..)

## Side quests

- Make a skill management binary handling
    - existing skills
    - Open API to skill
    - Documentation to skill
    - Exiting skillsets (superpowers, etc..)
- Make this skill manager invokable directly by loom, for example if the model says "I need to learn how to use this API, build me the skills from this OpenAPI file / url etc..
