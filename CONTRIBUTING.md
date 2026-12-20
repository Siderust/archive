# Contributing

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) in English. Install `uv tool install commitizen==4.20.1` and use `cz commit`. CI checks PR titles; keep the validated title and useful body when squash merging.

Commitizen is the sole version and changelog generator. Do not edit release version fields or generated changelog sections manually. From a clean release branch with all tags:

```sh
cz bump --dry-run --check-consistency
cz bump --yes --check-consistency
```

Review the generated commit and annotated tag, run Archive's existing release checks and publish only the validated tag on main. If squash merging, recreate an annotated tag on the merged commit with the name from `cz version --project --tag`.

The scheduled updater commits validated data changes as `fix(data)`, then delegates patch selection, metadata, changelog, release commit and annotated tag to Commitizen. Existing data-only history, registry collision, integrity, exact-tag and atomic-push checks remain. Since this migration changes non-data files, a normal reviewed release must establish a new published baseline before the scheduled updater resumes. No alternative manual patch generator is supported.

Initialize the shared DevOps tooling with `git submodule update --init --recursive` before using Commitizen. Preserve the Conventional Commit PR title as the merge commit subject.

Release PRs must contain one Commitizen commit directly on the current
`main`. CI replays that commit from its parent using the previous release
tag. Keep the leading `## [Unreleased]` placeholder intact. Ordinary PRs
still rehearse a disposable patch bump. Never push a tag to satisfy CI.
