---
title: Multi-stage builds
section: 02-building
level: Intermediate
docker_version: "28.0"
tags: [docker, build, multi-stage]
status: draft
---

# Multi-stage builds

## 1. Summary

A multi-stage build uses several `FROM` lines in one Dockerfile. Each stage has its own base and files. `COPY --from=<stage>` moves only the files you need into the final image. The build tools stay in the earlier stages.

## 2. Why it matters

Compiler, package manager, and test tools add hundreds of megabytes. They also add vulnerabilities. A multi-stage build keeps the runtime image small and reduces the attack surface.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Stage** | One `FROM` block with an optional name. |
| **`COPY --from`** | Copy files from an earlier stage or an image. |
| **Final stage** | The last stage. It becomes the image. |
| **`--target`** | Stop the build at this stage. |
| **`scratch`** | The empty base image. |

## 4. How it works

1. BuildKit builds only the stages that the target needs.
2. Named stages keep their files in the build cache.
3. `COPY --from=build /out/app /app` copies one file tree.
4. The final stage starts from a small runtime base.
5. Unused stages do not enter the image.

> **NOTE:** `--target` builds a development stage with debugging tools. Use it in local work, and build the default target for production.

## 5. Diagrams

```mermaid
flowchart TD
  B[Build stage] --> A[Artifact]
  A --> R[Runtime stage]
  R --> IMG[Final image]
```

The diagram shows one artifact path into a small runtime image.

```mermaid
sequenceDiagram
  participant K as BuildKit
  participant B as Builder stage
  participant F as Final stage
  K->>B: Compile
  B-->>K: /out/app
  K->>F: COPY --from=build
  F-->>K: Image
```

The sequence shows the single copy step between stages.

## 6. Example

```dockerfile
# syntax=docker/dockerfile:1

FROM golang:1.23 AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN CGO_ENABLED=0 go build -o /out/app .

FROM gcr.io/distroless/static:nonroot
COPY --from=build /out/app /app
USER nonroot:nonroot
ENTRYPOINT ["/app"]
```

## 7. Procedure

1. Do this: build the image **(changes the host)**.
   ```bash
   docker build -t app:small .
   ```
2. Do this: build the development stage only.
   ```bash
   docker build --target build -t app:dev .
   ```
3. Do this: compare the sizes.
   ```bash
   docker images 'app'
   ```
4. Do this: confirm that no shell is in the final image.
   ```bash
   docker run --rm app:small sh
   ```
   Expected: an error, because the image has no shell.
5. Do this: run the binary.
   ```bash
   docker run --rm app:small
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `COPY --from` fails | The stage name is wrong or not built. | Check the `AS` name and the order. |
| Final image lacks certificates | `scratch` has no CA bundle. | Copy `/etc/ssl/certs` or use `distroless`. |
| Binary cannot run | Built for another architecture. | Set `GOARCH` or `--platform`. |
| Image is still large | A heavy base in the final stage. | Use `alpine`, `distroless`, or `scratch`. |

## 9. Best practices

1. Name every stage.
2. Put the final stage last and keep it minimal.
3. Copy only the artifact, not whole directories.
4. Use `--target` for local and test builds.
5. Pin the runtime base tag.

## 10. Related topics

- [Dockerfile basics](01-dockerfile-basics.md)
- [Build context and `.dockerignore`](02-build-context-dockerignore.md)
- [Dockerfile snippets](../cheatsheets/dockerfile-snippets.md)

## 11. Check yourself

1. How many `FROM` lines does a two-stage build have?
2. Which flag stops at one stage?
3. Which base image has no files at all?
4. Which instruction copies the artifact?

<details>
<summary>Answers</summary>

1. Two.
2. `--target`.
3. `scratch`.
4. `COPY --from=<stage>`.

</details>

## 12. Quick reference

```bash
docker build -t app:small .
docker build --target build -t app:dev .
docker images app
docker history app:small
docker run --rm app:small
```
