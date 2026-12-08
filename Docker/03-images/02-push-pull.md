---
title: Push and pull
section: 03-images
level: Beginner
docker_version: "28.0"
tags: [docker, images, registry, push, pull]
status: draft
---

# Push and pull

## 1. Summary

`docker pull` downloads an image from a registry. `docker push` uploads one. Both use the registry name in the image reference. Only layers that the registry does not have are transferred.

## 2. Why it matters

Every deployment starts with a pull. A failed login, a wrong tag, or a missing layer stops the rollout. Registry access also decides build speed and cache hits.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Registry** | The server, for example `registry.example.com`. |
| **Repository** | A name inside the registry, for example `team/app`. |
| **Tag** | The version part after `:`. Default is `latest`. |
| **Credential store** | Where the login token is saved, for example the OS keychain. |

## 4. How it works

1. The daemon resolves the reference: registry, repository, tag.
2. It asks the registry for the manifest.
3. It compares the layer digests with the local store.
4. It downloads or uploads only the missing layers.
5. It writes the manifest.

`docker pull` prints `Already exists` for layers that are local. `docker push` prints `Layer already exists` for layers on the server.

> **NOTE:** Docker Hub limits anonymous pulls. Sign in before a CI build to get a higher limit.

## 5. Diagrams

```mermaid
flowchart TD
  B[Local build] --> T[Tag]
  T --> P[Push]
  P --> R[Registry]
  R --> L[Pull]
  L --> N[Node]
```

The diagram shows one image from build to node.

```mermaid
sequenceDiagram
  participant D as Docker
  participant R as Registry
  D->>R: GET manifest
  R-->>D: Digests
  D->>R: GET missing layers
  R-->>D: Blobs
```

The sequence shows a pull with a partial cache.

## 6. Example

```bash
docker login registry.example.com
docker tag app:1.0 registry.example.com/team/app:1.0
docker push registry.example.com/team/app:1.0
docker pull registry.example.com/team/app:1.0
```

## 7. Procedure

1. Do this: sign in **(changes the host)**.
   ```bash
   docker login
   ```
2. Do this: tag the image for the registry.
   ```bash
   docker tag app:1.0 ghcr.io/OWNER/app:1.0
   ```
3. Do this: push **(changes the registry)**.
   ```bash
   docker push ghcr.io/OWNER/app:1.0
   ```
4. Do this: remove the local copy **(changes the host)**.
   ```bash
   docker rmi ghcr.io/OWNER/app:1.0
   ```
5. Do this: pull it again and check the digest.
   ```bash
   docker pull ghcr.io/OWNER/app:1.0
   docker inspect ghcr.io/OWNER/app:1.0 --format '{{index .RepoDigests 0}}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `denied: requested access to the resource is denied` | Not signed in, or no write access. | `docker login` with a token that has push rights. |
| `unauthorized` | Expired token. | Sign in again. |
| `manifest unknown` | The tag was never pushed. | Push the tag, or check the spelling. |
| `toomanyrequests` | Registry rate limit. | Sign in, or use a mirror. |
| Push is slow | Large layers or a slow link. | Shrink the image and reuse base layers. |

## 9. Best practices

1. Use a token, not an account password.
2. Use a credential helper, not `docker login -p`.
3. Push immutable tags and a digest.
4. Push to a registry near the cluster.
5. Keep one naming scheme: `registry/team/image:tag`.

## 10. Related topics

- [Image management](01-image-management.md)
- [Registries and Harbor](../09-ecosystem/01-registries-harbor.md)
- [Image security and scanning](../09-ecosystem/02-image-security-scanning.md)

## 11. Check yourself

1. Which command uploads an image?
2. Which part of `reg/team/app:1.0` is the repository?
3. Which layers move on a second push?
4. Why sign in before a CI pull?

<details>
<summary>Answers</summary>

1. `docker push`.
2. `team/app` (with the registry prefix as part of the reference).
3. Only the new ones.
4. To avoid the anonymous pull limit.

</details>

## 12. Quick reference

```bash
docker login REGISTRY
docker tag app:1.0 REG/team/app:1.0
docker push REG/team/app:1.0
docker pull REG/team/app:1.0
docker logout REGISTRY
```
