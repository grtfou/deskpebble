# CLAUDE.md

English | [繁體中文](CLAUDE.zh-TW.md)

Instructions for AI agents working on DeskPebble. Read only the English documents; each `*.zh-TW.md` file is the Traditional Chinese copy for the user.

## 1. Start: a new conversation or a new task

1. Before changing anything or answering, read doc/project.md (goal, rules, architecture) and doc/handoff.md (current state, Next Steps). Claude Code loads both at the end of this file; other agents open them first. Read them quietly, without narrating it.
2. Begin the first reply of each conversation with one sentence: 「已讀取交接進度，目前將從 [Next Steps 第一項] 繼續」, with the first Next Step filled in. If the user asks for something else, still name the first Next Step in that sentence, and say you will handle their request first.
3. Before each new task in the same conversation, read doc/handoff.md again: another agent may have changed it.
4. If either file is missing, scan the folders and the code, and write a first version (doc/project.md: the blueprint; doc/handoff.md: the starting state, in the format of section 3; each with its `.zh-TW.md` copy). Then start the user's task.

## 2. While working

Follow the tech stack, architecture and rules in doc/project.md strictly. To change any of them, ask the user first.

## 3. Wrap-up: after each piece of work

Without waiting to be asked, whenever you finish a feature change, solve a problem, or are about to end a turn of implementation:

1. Update doc/handoff.md, then its copy doc/handoff.zh-TW.md. Keep it short. It must hold:
   - **Last updated**: date and time (UTC+8);
   - **Done this round**: the files changed and what their logic now does;
   - **Blockers / known issues**, if any;
   - **Next Steps**, in priority order; the first one names the file the next agent opens first and what to do there.
2. If the architecture, the folder layout or the tech stack changed, update doc/project.md and its copy too.
3. Subagents do not edit doc/project.md or doc/handoff.md; the agent that talks with the user does.
4. Never commit a change that only touches the handoff files (or other agent docs) on its own, unless the user asks. Leave it uncommitted; it goes into the next commit for a feature or fix.

A Stop hook (`.claude/hooks/check-docs.sh`) stops you once if files changed after doc/handoff.md was last updated, or if an English document changed after its Chinese copy.

## Documents

Every document has two versions with the same content: English (`name.md`) and Traditional Chinese (`name.zh-TW.md`). Write the English one first, then the Chinese copy. This includes this file.

## Loaded by Claude Code

@doc/project.md
@doc/handoff.md
