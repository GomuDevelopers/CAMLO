# Main Branch Review and Test Policy

The requested owner is **@rustnew**. The committed policy is a configuration to
apply and verify in GitHub; its presence in Git alone does not protect a branch.

## Required Controls

- All changes to `main` must arrive through a pull request.
- `.github/CODEOWNERS` makes @rustnew the sole owner of every path, including
  ownership rules, workflows and this policy.
- One approving code-owner review is mandatory. Approvals by other contributors
  cannot satisfy this requirement. Other contributors may still comment/review.
- New changes dismiss stale approvals, and all review conversations must be resolved.
- `PR checks (Linux)` and `PR checks (Windows)` must succeed from GitHub Actions.
- The PR must be up to date with `main` before merging.
- The push/merge allow-list names only @rustnew; review and CI requirements also
  apply to administrators.
- Administrators are subject to the same protection, with no PR bypass allowances.
- Force pushes, branch deletion and fork syncing are disabled.

GitHub does not permit an author to approve their own pull request. With a single
required owner and no bypass, PRs authored by @rustnew cannot meet the approval
requirement. They need a separately agreed ownership/review policy; this setup
does not silently add an exception.

## CI Scope

The PR workflow runs on every PR targeting `main`, without path exclusions, and
also tests pushes to `main` and merge-group events. It uses read-only repository
permissions and no secrets; it does not use `pull_request_target` to execute
contributor code.

Both operating systems check documentation, generated backlog consistency and
Python automation tests. The Rust workspace is not implemented yet. Once a root
`Cargo.toml` exists, the same jobs also require Rustfmt, Clippy without warnings
and locked Cargo workspace tests. Current checks do not claim to test an agent
that has not yet been built.

First-time external contributors may need a maintainer to approve running their
workflow. A pending or absent required check must not be bypassed.

## Activate and Verify

The administrator must have access to `GomuDevelopers/CAMLO` with **Administration:
write**. The ordinary GitHub Actions repository token cannot administer branch
protection. The connected GitHub integration may also lack that permission even
when the signed-in user is an administrator.

After the setup commit is on `main` and both CI jobs have succeeded, run from the
repository root using GitHub CLI authenticated as @rustnew:

```bash
python scripts/protect_main.py --apply
```

The script confirms the account, administrator access, remote CODEOWNERS and
successful checks on the current `main` revision. It applies
[the reviewed policy](../.github/main-protection.json), then reads it back to
verify the enforcement. It stops when an existing different protection is found
rather than replacing it silently.

To inspect the payload without network access or verify the active settings:

```bash
python scripts/protect_main.py --print
python scripts/protect_main.py --verify
```

Do not paste tokens into source files, issue bodies or logs. Use the normal
GitHub CLI login; no token needs to be committed or sent to the assistant.

## References

- [GitHub branch protection](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Required code-owner reviews](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners)
- [Branch protection API and administration permission](https://docs.github.com/en/rest/branches/branch-protection)
- [Reviewing a PR and author limitations](https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/approving-a-pull-request-with-required-reviews)
