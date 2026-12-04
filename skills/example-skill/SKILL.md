---
name: example-skill
description: Example of the skill format. Copy this folder to start a new skill; not real guidance.
kind: skill
applies_to: [gui]
version: 1
enabled: true
example: true
---
# Example skill

This file shows the format of a StudCraft skill. It is an example, not real guidance.

A skill is a folder `skills/<name>/` with this `SKILL.md`. The block at the top (between the `---`
lines) is the frontmatter:

- `name`: the folder name (a-z, 0-9 and `-`).
- `description`: one line saying when an agent should use it.
- `kind`: `skill` here (`rule` for files in `rules/`).
- `applies_to`: what it is for, such as `[gui]`.
- `version`: raise it when the text changes.
- `enabled`: `false` hides it from `studcraft.skills.list`.
- `example`: `true` only for format examples like this one.

Below the frontmatter go the instructions. Longer material goes in `references/`; an agent reads
it only when needed, with `studcraft.skills.get {name, reference: "notes.md"}`.

Write about the app as StudCraft and its design files as StudCraft files (`.studcraft`).
