---
title: Image security and scanning
section: 09-ecosystem
level: Intermediate
docker_version: "28.0"
tags: [docker, ecosystem, security, scanning]
status: draft
---

# Image security and scanning

## 1. Summary

An image carries its base OS, its libraries, and its build tools. Each of them can carry a known vulnerability. Scanning compares the package list with a vulnerability database. A minimal base and a non-root user remove most findings before a scan runs.

## 2. Why it matters

A scanner finds what is already in the image. It cannot fix the image. The fix is a smaller base, pinned and updated dependencies, and no build tools in the final stage. A scan in CI blocks a bad image early.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **CVE** | A public identifier for one vulnerability. |
| **SBOM** | The list of components in the image. |
| **Base image** | The image named by `FROM`. |
| **Distroless** | An image with only the runtime files. |
| **Signing** | A cryptographic proof of the image publisher. |

## 4. How it works

1. The scanner reads the image layers and the package database.
2. It builds an SBOM: OS packages, language packages, and files.
3. It matches versions against a vulnerability feed.
4. It reports by severity and fix availability.
5. A policy step fails the build above a threshold.

> **NOTE:** A clean scan today can be dirty tomorrow, because new CVEs are published. Scan on push and again on a schedule.

## 5. Diagrams

```mermaid
flowchart TD
  IMG[Image] --> SB[SBOM]
  SB --> DB[CVE feed]
  DB --> RP[Report]
  RP --> PL{Policy}
  PL --> OK[Allow]
  PL --> BL[Block]
```

The diagram shows the scan and the gate.

```mermaid
sequenceDiagram
  participant CI as CI
  participant S as Scanner
  CI->>S: Scan image
  S-->>CI: Findings
  CI->>CI: Fail above threshold
```

The sequence shows a CI gate.

## 6. Example

```bash
docker run --rm -v /var/run/docker.sock:/var/run/docker.sock \
  aquasec/trivy image --severity HIGH,CRITICAL app:1.0

docker run --rm aquasec/trivy image --format spdx-json -o sbom.json app:1.0
```

## 7. Procedure

1. Do this: scan the image.
   ```bash
   docker run --rm -v /var/run/docker.sock:/var/run/docker.sock \
     aquasec/trivy image app:1.0
   ```
2. Do this: show only fixable high findings.
   ```bash
   docker run --rm -v /var/run/docker.sock:/var/run/docker.sock \
     aquasec/trivy image --severity HIGH --ignore-unfixed app:1.0
   ```
3. Do this: check the user of the image.
   ```bash
   docker inspect app:1.0 --format '{{.Config.User}}'
   ```
4. Do this: rebuild on a smaller base and scan again.

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Hundreds of findings | A full OS base with old packages. | Use `alpine`, `slim`, or `distroless`. |
| Findings are not fixable | The package has no newer release. | Remove the package, or accept with a record. |
| Image runs as root | No `USER` instruction. | Add an unprivileged `USER`. |
| Scan fails in CI | No database access or no cache. | Pre-pull the DB, or use a mirror. |

## 9. Best practices

1. Start minimal. Add only what you need.
2. Scan on every push.
3. Fail the build on fixable critical findings.
4. Add `USER` and drop capabilities.
5. Sign images and verify the signature at deploy time.

## 10. Related topics

- [Registries and Harbor](01-registries-harbor.md)
- [Dockerfile basics](../02-building/01-dockerfile-basics.md)
- [Multi-stage builds](../02-building/03-multi-stage-builds.md)

## 11. Check yourself

1. What does an SBOM list?
2. Why can a clean image become vulnerable later?
3. Which instruction prevents a root container?

<details>
<summary>Answers</summary>

1. The components and versions in the image.
2. New CVEs are published against unchanged packages.
3. `USER`.

</details>

## 12. Quick reference

```bash
docker run --rm -v /var/run/docker.sock:/var/run/docker.sock aquasec/trivy image IMG
docker inspect IMG --format '{{.Config.User}}'
docker history IMG
docker run --rm --user 1000:1000 IMG
```
