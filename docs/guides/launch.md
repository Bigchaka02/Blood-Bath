# Launch guide

For the owner. Do the stages in order. You do not need to know how the workflows work.

None of this has been run for BloodBath. [What nobody has seen work yet](#what-nobody-has-seen-work-yet) lists what is most likely to surprise you.

**Where to read a result.** Open **Actions**, open the run, then look at its **Summary** page. A red run names the failed job; open it to read the message.

## Before you start

1. Know what is open: [reviews](../reviews/README.md). The 36 apps are in `registry/apps`.
2. Open the branch menu on the front page of `github.com/Bigchaka02/Blood-Bath`. You should see `main` and `claude/zealous-goodall-dd6m8k`, the branch with the code. If the second is missing or behind, push it from the computer that holds the code.

`main` holds only the license and a stub README until stage 1.

## 1. Put the code on main

The workflows and their **Run workflow** buttons only appear once they are on `main`.

1. Open `github.com/Bigchaka02/Blood-Bath/compare/main...claude/zealous-goodall-dd6m8k`.
2. Choose **Create pull request**.
3. Wait until the checks finish.

| Workflow | Job | You should see |
|---|---|---|
| CI | Test | Green. It downloads real apps, so it can take a while |
| CI | Test on ubuntu-24.04-arm | Green. The first ARM64 run |
| CI | Test on macos-15 | Green. The first Mac run |
| Registry | build | Green |
| Registry | publish | Skipped |
| Dependencies | cargo-deny | Green |
| Workflows | Actions are pinned to commits | Green |
| Worker | test | Skipped |

If one is red, open it. For a failed download, choose **Re-run failed jobs**. Otherwise do not merge; give the message to whoever works on the code.

4. Choose **Merge pull request** and confirm.

**CI costs from the start.** `ci.yml` does not wait for `BLOODBATH_LIVE`: its Mac and ARM64 jobs run on every pull request that changes more than documents and app manifests, and again on `main`. In a private repository the Actions minutes are billed to the account, and Mac minutes cost more than Linux ones.

Afterwards CI, Dependencies and Workflows run again on `main`. Runs of Registry, Compat, Site and Worker may show as skipped. That is right: they are asleep.

## 2. Add the two keys

1. Get a VirusTotal key: make an account at virustotal.com and copy the API key. Read VirusTotal's terms for what a free key may be used for. BloodBath paces itself to the free key's 4 requests a minute.
2. Get an Anthropic key in the Claude Console. It is paid: what the source review reads is billed to that account.
3. Open **Settings → Secrets and variables → Actions → Secrets**.
4. Add the repository secret `VIRUSTOTAL_API_KEY`.
5. Add the repository secret `ANTHROPIC_API_KEY`.

GitHub does not show the values again.

## 3. Check the apps

This scans the listed apps, has their source reviewed and runs their Linux x86-64 programs in a sandbox. The source review uses Claude Haiku 5.5: up to three prompts of about 70,000 tokens of source for each app, which you pay for ([pricing](https://platform.claude.com/docs/en/about-claude/pricing)).

1. Open **Actions → New app check** and choose **Run workflow** on `main`.
2. In the box "Listed apps to check", type `all`, and start it.
3. When the run ends, read its summary: one row for each app.

The run is green only when every app is clear. Nothing is commented on, merged or changed by it.

| Symbol | Meaning | What to do |
|---|---|---|
| ✅ | Passed | Nothing |
| ⚠️ | Worth knowing | Read it |
| ➖ | Could not be confirmed | Read it |
| ⏳ | Not finished | Wait and run it again with `all`. What Claude already read is not read again |
| 👀 | You decide, or it did not run | Read the reason. For "Not run", check the two secret names and the run's red job |
| ❌ | Failed | Read the app's section. Keep the app only if you understand why the check is wrong |

Anomaly's own tools are not release files on GitHub, and their feed names no source. Expect to decide about Provenance and the source review for them. The sandbox runs only Linux x86-64, so the two Mac-only apps are not run.

**To accept a VirusTotal false alarm**, only after you have read the file's VirusTotal page: add this to `registry/security.toml`, and put the change on `main`.

```toml
[[accept]]
app = "the-app-id"
sha256 = ["the file's 64 characters"]
```

The entry lets the Registry offer exactly that file. This check still shows the flag.

**To pull an app or one release:** add a `[[block]]` entry to the same file ([how](../../CONTRIBUTING.md#maintainers)).

Do not go on while an app is marked ❌ and you have not decided about it.

## 4. Build the first index

The index is the list that installed copies read.

1. Open **Actions → Registry** and choose **Run workflow** on `main`.
2. Tick "Start from nothing, with no published index or compatibility results to compare with" (`first_run`). Leave the other box empty.
3. Start it. It can take a while: VirusTotal is asked 4 times a minute, and at most 72 times in one build.

The 36 apps have more files than one build may ask VirusTotal about, so expect the first build to leave some apps waiting.

You should see "The new index lists N applications." on the summary, and a release named **Registry index** on the Releases page. Do not delete that release: the files BloodBath reads live there.

| You see | Do |
|---|---|
| "It is not published." | No app got through. If they are all waiting, run it again later, box ticked |
| "Waiting for VirusTotal", and the index was published | Go on to stage 5. Then run Registry with no box ticked, until the heading is gone |
| "Applications a maintainer must check" | Read it. The same text is in an issue named "Registry alert: …" |
| "VIRUSTOTAL_API_KEY is not set" | Check the secret's name |

## 5. Test the installs

1. Open **Actions → Compat** and choose **Run workflow** on `main`.
2. Tick "Start with no earlier results, so every application is tested again" (`first_run`). Leave the other box empty.
3. Start it.

It runs on Linux x86-64, Linux ARM64 and Mac machines. In a private repository the Mac minutes are the expensive ones.

You should see "Kept N new reports." on the summary, and `compat.json` among the files of the **Registry index** release. Compat then starts Registry by itself.

| You see | Do |
|---|---|
| "Offered releases that failed a test" | The app stays listed, with a label. Read why, and pull it if it should not be offered |
| "Kept 0 new reports." or no `compat.json` | Run this stage again, box ticked |
| Fewer reports than apps | The test stops starting new apps after 45 minutes. Run Compat again with no box ticked |

**From here on, do not tick `first_run` again.** Without it a Registry run needs `compat.json`, and fails until there is one.

## 6. Make the repository public

Skip this if it is public already. Everything in it, including its history, becomes readable by anyone.

1. Open **Settings → General** and scroll to the bottom.
2. Choose **Change visibility**, then **Public**.

## 7. Switch on private vulnerability reports

Open **Settings → Advanced Security** and enable **Private vulnerability reporting**. [`SECURITY.md`](../../.github/SECURITY.md) sends people there.

## 8. Make the labels

Open **Issues → Labels** and make `recheck`, `hold` and `new app` (with the space). The workflows make the others.

## 9. Build the index again, to attest it

GitHub attests where a file came from only in a public repository. If the repository was private in stage 4, open **Actions → Registry** and run it with nothing ticked. The publish job's step "Attest provenance of the index" should run rather than be skipped. Release stops without that.

## 10. Make the first release

1. Open **Actions → Release** and choose **Run workflow** on `main`.
It builds on three machines: Linux x86-64, Linux ARM64 and a Mac. None of these builds has run before.

2. When it ends, the summary says "The draft of v0.1.0 is ready:" and gives a link.
3. Read the draft. It should have downloads for all three systems, a `.sha256` file for each, and `SHA256SUMS`. [packaging/README.md](../../packaging/README.md) lists them. The Mac programs are not signed or notarized.
4. Choose **Publish release**. You cannot take back downloads people have made.
5. Run **Actions → Registry**, nothing ticked. Installed copies learn of a new version from the index.

Publishing makes the tag `v0.1.0`, which starts a Release run that shows as skipped. That is right.

| Release says | Do |
|---|---|
| "No index is published. Run the Registry workflow first." | Stage 4 |
| "The published index is not attested by the Registry workflow on main." | Stage 9 |
| "v0.1.0 is published already. Set a new version first." | It is done. A later release needs a new version number in the code |

## 11. Wake the schedules

Only after stage 5: the scheduled Registry runs need `compat.json`.

1. Open **Settings → Secrets and variables → Actions → Variables**.
2. Add the repository variable `BLOODBATH_LIVE` with the value `true`.

From now on the workflows run by themselves, and a pull request that adds an app is checked with your two keys, which can cost money. To put everything back to sleep, delete the variable.

## Optional: the website and the API

Stages 1 to 11 work without this. The website needs a domain of its own, because its links start at the root. For the API, the domain's DNS has to be on Cloudflare.

`bloodbath.example` and `api.bloodbath.example` are placeholders. The programs contain the address too, so a release built before you change it keeps the placeholder.

1. Buy a domain.
2. On a computer with git and GNU sed, in an up-to-date copy of `main`, put your domain in place of `YOUR.DOMAIN` and run:

   ```sh
   git grep -lz 'bloodbath\.example' -- . ':!docs' | xargs -0 sed -i 's/bloodbath\.example/YOUR.DOMAIN/g'
   ```

   This changes `api.bloodbath.example` too.
3. Put the change on `main`.
4. Open **Settings → Pages**. Under Source, choose **GitHub Actions**.
5. On the same page, enter your domain under **Custom domain** and set the DNS records GitHub asks for.
6. Add the variable `BLOODBATH_SITE` with the value `true`.
7. Run **Actions → Site**. You should then see the website at your domain.

Do the website before the API, because the API reads its data from the website.

8. In Cloudflare, make an API token with **Workers Scripts: Edit** on your account and **Workers Routes: Edit** on your domain's zone.
9. Add the secret `CLOUDFLARE_API_TOKEN` (that token) and the variable or secret `CLOUDFLARE_ACCOUNT_ID`.
10. Run **Actions → Worker** on `main`. The deploy job should be green, and `api.` plus your domain should answer.

A green run that says "CLOUDFLARE_API_TOKEN is not set: not deploying." deployed nothing.

## What nobody has seen work yet

| What | First seen at |
|---|---|
| The workflows on GitHub | Stage 1 |
| Real answers from VirusTotal and Claude | Stages 3 and 4 |
| The sandbox and the install tests with the real apps | Stages 3 and 5 |
| Attestations | Stage 4 or 9 |
| The ARM64 and Mac tests | Stage 1 |
| The builds for all three systems and the draft release | Stage 10 |
| GitHub Pages and the Worker | The website part |
