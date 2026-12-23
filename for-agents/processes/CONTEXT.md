# Process catalog

Repeatable operational and maintenance workflows in Pantheon. Open [_index.md](_index.md) and read only the card matching your task.

## Inputs

- Reference (every run): `../_meta/schema.md`
- Reference (every run): `../objects/CONTEXT.md`

## Check

Every process card links its consumed and produced object cards in frontmatter, cites source lines, and passes `python3 -I for-agents/_tools/links.py for-agents`.
