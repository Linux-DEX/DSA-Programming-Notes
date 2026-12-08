---
title: Images and layers
section: 01-architecture
level: Beginner
docker_version: "28.0"
tags: [docker, architecture, images, layers]
status: draft
---

# Images and layers

## 1. Summary

An image is a stack of read-only layers plus a small config file. Each Dockerfile instruction that changes the filesystem adds one layer. Docker reuses a layer when the instruction and the input files are the same. A container adds one writable layer on top of the stack.

## 2. Why it matters

Layer reuse makes builds fast and pulls small. Layer order decides the cache. Image size decides pull time and disk use. You control both with the Dockerfile.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Layer** | One immutable filesystem change. |
| **Config** | The JSON with `CMD`, `ENV`, ports, and the layer list. |
| **Parent image** | The image named by `FROM`. |
| **Diff ID** | The hash of one uncompressed layer. |
| **Digest** | The hash of the manifest, for example `sha256:...`. |

## 4. How it works

1. Docker runs each instruction in a temporary container.
2. The filesystem change becomes a layer.
3. The layer gets a content hash.
4. Docker stores the layer once under `/var/lib/docker`.
5. The image config lists the layers in order.
6. On pull, Docker downloads only the missing layers.

A layer is shared by every image that uses it. Ten images from `node:22-alpine` share the same base layers on disk.

> **NOTE:** `RUN`, `COPY`, and `ADD` make layers. `ENV`, `CMD`, `LABEL`, and `EXPOSE` change only the config.

## 5. Diagrams

```mermaid
flowchart TD
  L1[Base layer] --> L2[Deps layer]
  L2 --> L3[App layer]
  L3 --> L4[Writable layer]
  L4 --> C[Container]
```

The diagram shows the read-only stack under one container.

```mermaid
sequenceDiagram
  participant C as Client
  participant D as Daemon
  participant R as Registry
  C->>D: docker pull app:1.0
  D->>R: HEAD manifest
  R-->>D: Layers present?
  D->>R: GET missing layers
  R-->>D: Blobs
```

The sequence shows that only missing layers move.

## 6. Example

```dockerfile
FROM node:22-alpine
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
RUN npm run build
```

```bash
docker history app:1.0
docker image inspect app:1.0 --format '{{len .RootFS.Layers}}'
```

## 7. Procedure

1. Do this: build the image.
   ```bash
   docker build -t app:1.0 .
   ```
2. Do this: show the layers and their sizes.
   ```bash
   docker history app:1.0
   ```
3. Do this: check the layer count.
   ```bash
   docker inspect app:1.0 --format '{{len .RootFS.Layers}}'
   ```
4. Do this: change one source file and rebuild.
   ```bash
   touch src/index.js && docker build -t app:1.1 .
   ```
   Expected: `CACHED` on the install step.
5. Do this: list shared layers.
   ```bash
   docker system df -v | head -20
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Every build re-downloads packages | `COPY . .` before the install step. | Copy the lock file first. |
| Image is much larger than the app | Build tools in the final stage. | Use a multi-stage build. |
| `docker history` shows `<missing>` | The image came from a registry with squashed layers. | Pull the source Dockerfile instead. |
| Pull is slow on every host | No shared base layer tag. | Use one common, pinned base image. |

## 9. Best practices

1. Put the least-changing files first.
2. Merge related `RUN` steps and clean caches in the same step.
3. Pin base images by tag or digest.
4. Keep the number of layers small but readable.
5. Use `docker history` to find the big layer.

## 10. Related topics

- [Docker Engine](01-docker-engine.md)
- [Dockerfile basics](../02-building/01-dockerfile-basics.md)
- [Image management](../03-images/01-image-management.md)

## 11. Check yourself

1. Which instructions create a layer?
2. Where does one container write its changes?
3. Which command shows layer sizes?
4. Why do two images share disk space?

<details>
<summary>Answers</summary>

1. `RUN`, `COPY`, and `ADD`.
2. In the thin writable layer on top of the image.
3. `docker history`.
4. They use the same layer hashes, and Docker stores each layer once.

</details>

## 12. Quick reference

```bash
docker history IMAGE
docker inspect IMAGE --format '{{len .RootFS.Layers}}'
docker image inspect IMAGE --format '{{.Size}}'
docker system df -v
```
