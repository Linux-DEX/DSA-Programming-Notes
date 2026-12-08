---
title: Build context and .dockerignore
section: 02-building
level: Beginner
docker_version: "28.0"
tags: [docker, build, context, dockerignore]
status: draft
---

# Build context and .dockerignore

## 1. Summary

The build context is the set of files that `docker build` sends to the builder. The path argument sets it. `.dockerignore` removes files from that set. A small context builds faster and keeps secrets out of the image.

## 2. Why it matters

A large context costs time on every build, even with a full cache. An ignored `.env` or `.git` directory prevents a leak. Chained `COPY` failures usually come from a wrong context path.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Context** | The directory or URL sent to the builder. |
| **`.dockerignore`** | A list of paths excluded from the context. |
| **Dockerfile** | Not part of the context by default, but it is read. |
| **Remote context** | A Git URL or a tar stream. |

## 4. How it works

1. The CLI collects the files under the context path.
2. It applies `.dockerignore` patterns.
3. It sends the result to BuildKit.
4. `COPY` and `ADD` can read only the files in that result.

Patterns use Go filepath matching. `**` matches nested paths. A leading `!` re-includes a path.

> **NOTE:** A file sent in the context is not in the image unless a `COPY` instruction adds it. Ignoring it still saves time and prevents accidents.

## 5. Diagrams

```mermaid
flowchart TD
  S[Source tree] --> IG[.dockerignore]
  IG --> CTX[Context]
  CTX --> B[BuildKit]
  B --> IMG[Image]
```

The diagram shows how files reach the builder.

```mermaid
sequenceDiagram
  participant C as CLI
  participant B as BuildKit
  C->>B: Send context
  B->>B: Apply ignore rules
  B-->>C: Build result
```

The sequence shows the transfer before any instruction runs.

## 6. Example

`.dockerignore`:

```
.git
node_modules
*.log
.env
.env.*
dist
Dockerfile
docker-compose*.yml
```

```bash
docker build -t app:1.0 .                 # Context is the current directory
docker build -t app:1.0 ./app             # Smaller context
docker build -t app:1.0 -f app/Dockerfile .
```

## 7. Procedure

1. Do this: measure the context size.
   ```bash
   du -sh .
   ```
2. Do this: build with progress output.
   ```bash
   docker build --progress=plain -t app:1.0 . 2>&1 | head -20
   ```
3. Do this: read the "transferring context" line. Compare it with step 1.
4. Do this: add the large paths to `.dockerignore`.
5. Do this: build again and compare the transfer size.
6. Do this: check that no secret entered the image.
   ```bash
   docker run --rm app:1.0 ls -a /app
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Build sends gigabytes | No `.dockerignore`, or the context is `/`. | Ignore `.git`, `node_modules`, and build output. |
| `COPY` cannot find a file | The path is outside the context. | Build from a higher directory, or move the file. |
| `.env` is inside the image | It was copied and not ignored. | Add it to `.dockerignore` and rebuild. |
| Ignore rule does not match | Wrong pattern syntax. | Use `**/name` for nested paths. |
| Context changes on every build | The context holds logs or caches. | Ignore those paths. |

## 9. Best practices

1. Keep the Dockerfile next to the code it builds.
2. Always add `.dockerignore`.
3. Ignore `.git`, `.env*`, `node_modules`, `dist`, and editor files.
4. Build from the smallest directory that the Dockerfile needs.
5. Never put a secret in the context. Use `--secret`.

## 10. Related topics

- [Dockerfile basics](01-dockerfile-basics.md)
- [Multi-stage builds](03-multi-stage-builds.md)
- [Image security and scanning](../09-ecosystem/02-image-security-scanning.md)

## 11. Check yourself

1. What is the build context?
2. Which file removes paths from the context?
3. Does an ignored file reach the image?
4. Why does a large context slow down a cached build?

<details>
<summary>Answers</summary>

1. The files that the client sends to the builder.
2. `.dockerignore`.
3. Only if another instruction adds it, and it is not in the context, so no.
4. The client still sends the files, and hashing costs time.

</details>

## 12. Quick reference

```bash
du -sh .                                   # Context size
docker build --progress=plain -t app:1.0 . # Show steps
docker build -t app:1.0 ./app              # Small context
docker build -t app:1.0 -f app/Dockerfile .
```
