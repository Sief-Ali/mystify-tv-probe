# Releasing Mystify TV Probe

Stable releases follow the same guarded tag-based process used by the Madarek desktop app.

## One-time Android signing setup

Android updates must be signed with the same certificate as the currently installed app. Create one release keystore and keep a secure offline backup. Never commit the keystore or its passwords to Git.

Create the keystore on a trusted machine:

```bash
keytool -genkeypair -v \
  -keystore mystify-tv-release.jks \
  -alias mystify-tv \
  -keyalg RSA -keysize 4096 -validity 10000
```

Open the repository's **Settings → Secrets and variables → Actions** and create these repository secrets:

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | Base64-encoded contents of the JKS file |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | The alias used above (`mystify-tv`) |
| `ANDROID_KEY_PASSWORD` | Password for that key |

On Linux, produce the base64 value with:

```bash
base64 -w 0 mystify-tv-release.jks
```

Copy the output directly into the `ANDROID_KEYSTORE_BASE64` secret. Do not paste the output into a terminal transcript, issue, PR, or commit.

**Back up the JKS file and passwords.** Losing the signing key prevents future signed updates from replacing an existing installation.

## Versioning

The repository's `VERSION` file is the release version source. Keep the package version in `Cargo.toml` identical to it.

Use stable semantic versions only:

- `v0.1.0` — first stable probe release
- `v0.1.1` — backwards-compatible fixes
- `v0.2.0` — backwards-compatible feature additions
- `v1.0.0` — first stable milestone

Before a release, update both `VERSION` and `Cargo.toml` on `development`, run the checks, and merge the PR into `main`.

## Publish a release

After the release commit is on `main`:

```bash
git switch main
git pull --ff-only origin main
git tag -a v0.1.0 -m "Mystify TV Probe v0.1.0"
git push origin v0.1.0
```

Pushing a `v*` tag starts the release workflow. It verifies:

1. The tag uses `vMAJOR.MINOR.PATCH`.
2. The tag version matches `VERSION` and the Cargo package version.
3. The tagged commit is already merged into `main`.
4. Android signing secrets are present.

The workflow tests Rust, builds the ARM64 Android native library, produces a signed APK and AAB, verifies the APK signature, creates SHA-256 checksums, and publishes or updates the GitHub Release.

The same workflow can be run manually from **Actions → Publish Android TV release** by supplying an existing tag. Manual dispatch does not bypass tag or main-branch validation.

## Release artifacts

| Asset | Purpose |
| --- | --- |
| `Mystify-TV-Probe-vX.Y.Z-android-arm64.apk` | Direct installation on Android TV |
| `Mystify-TV-Probe-vX.Y.Z-android-arm64.aab` | Store distribution |
| `SHA256SUMS` | Integrity verification |

## Optional API endpoint for release builds

By default, Android Emulator builds use `http://10.0.2.2:3000/hello`. A physical TV cannot use that emulator-only host address.

To bake a reachable API URL into release builds, add the repository Actions variable `MYSTIFY_TV_PROBE_API_URL`. The value is passed to the build at compile time. Use an HTTPS endpoint for a public or production service; the manifest's cleartext HTTP allowance is for this development probe only.
