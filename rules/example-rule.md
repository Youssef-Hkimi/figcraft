---
name: example-rule
description: Example of the rule format. Copy this file to start a new rule; not a real rule.
kind: rule
applies_to: [gui]
version: 1
enabled: true
example: true
---
# Example rule

This file shows the format of a StudCraft rule. It is an example, not a real rule.

A rule is one file `rules/<name>.md`: the same frontmatter as a skill (with `kind: rule`), then
the rule text. Rules are short statements an agent must follow while it works, for example
"every button is at least 44 pixels tall on mobile". Call the app StudCraft and its design files
StudCraft files (`.studcraft`).
