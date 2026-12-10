# WorkForge workspace

This directory contains the planning workspace for this repository. Requirements
live in `inbox/`; generated provider state and agent context live in `output/`.

## Contributor workflow

1. Copy `.env.example` to `.env` and add your provider credentials.
2. Validate access with `uvx workforge@3.6.0 providers test --workspace .workforge`.

Run WorkForge through `uvx workforge@3.6.0` so contributors use an isolated CLI
without installing it into the project.

### Start from a requirement

Create `inbox/<requirement>.md` with one `## Title` section per planning item,
optional metadata such as `Labels: docs`, a description, and task lines such as
`- [id: verify-ci] Verify that all CI jobs pass`. Each task ID must be unique
within its `## Title` section. Keep the ID when rewording or moving a task.
Then preview it before any external write:

`uvx workforge@3.6.0 preview .workforge/inbox/<requirement>.md --workspace .workforge`

For publication approval, show the dry-run summary with its destination,
items, tasks, and local output path:

`uvx workforge@3.6.0 create .workforge/inbox/<requirement>.md --workspace .workforge --dry-run --summary`

After explicit approval of the displayed draft and destination, create and save
the provider items:

`uvx workforge@3.6.0 create .workforge/inbox/<requirement>.md --workspace .workforge --execute --save`

### Continue existing items

Discover existing provider items into the default `discovered` output:

`uvx workforge@3.6.0 discover --workspace .workforge --save`

Claim the selected item and move it into progress:

`uvx workforge@3.6.0 claim-item discovered --workspace .workforge --item <id> --assignee @me`

`uvx workforge@3.6.0 move-item discovered --workspace .workforge --item <id> --status doing`

Read the task IDs returned in `tasks[].id` by `status` and use them to keep the
issue checklist synchronized:

```bash
uvx workforge@3.6.0 status discovered --workspace .workforge
uvx workforge@3.6.0 complete-task discovered --workspace .workforge --item <id> --task <task-id>
```

Existing issues without explicit IDs still return positional IDs such as
`task-1`. To apply IDs from the inbox to an existing issue, first make sure its
saved Workforge mapping points to the right issue. Preview the update with
`uvx workforge@3.6.0 update .workforge/inbox/<requirement>.md --workspace .workforge`.
Keep the existing task titles during this first update so Workforge can match
them and preserve their completion status. Use `--execute --save` after review
and verify the resulting IDs and completion status.

For direct GitHub lookups, run `item-context --item <issue-number>` or
`pr-context --pr <pr-number>` with `uvx workforge@3.6.0` and
`--workspace .workforge`. PR context includes checks for the head commit.
Use a saved source for local technical references and task updates.

Never commit `.env` or `output/`. See the repository's contributor and agent
guides for its development, validation, and pull request rules. See the
[WorkForge README](https://github.com/Nanielito/workforge#quick-start) for `uv`
installation, provider configuration, and the complete command reference.
