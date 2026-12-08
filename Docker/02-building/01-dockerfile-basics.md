---
title: Dockerfile basics
section: 02-building
level: Beginner
docker_version: "28.0"
tags: [docker, build, dockerfile]
status: draft
---

# Dockerfile basics

## 1. Summary

A Dockerfile is a text file with build instructions, one per line. Each instruction runs in order. The result is an image. The important instructions are `FROM`, `WORKDIR`, `COPY`, `RUN`, `USER`, `EXPOSE`, `ENTRYPOINT`, and `CMD`.

## 2. Why it matters

The Dockerfile is the source of the image. A wrong base, a root user, or a shell-form entrypoint causes faults that appear much later. A good Dockerfile builds fast and runs safely.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`FROM`** | The base image. Always the first instruction. |
| **`RUN`** | A command during the build. |
| **`COPY`** | Files from the build context into the image. |
| **`ENTRYPOINT`** | The fixed command of the container. |
| **`CMD`** | The default arguments, or the default command. |
| **Exec form** | JSON array form, for example `["node","app.js"]`. |

## 4. How it works

1. Docker reads the Dockerfile line by line.
2. It runs each instruction in a temporary container.
3. It records the filesystem change as a layer.
4. It writes the final config: env, user, entrypoint.
5. It tags the result.

`ENTRYPOINT` and `CMD` combine. `ENTRYPOINT` is the command. `CMD` supplies the default arguments. A command on `docker run` replaces `CMD`.

> **NOTE:** The shell form `CMD node app.js` runs through `/bin/sh -c`. Signals then reach the shell, not your process. Use the exec form.

## 5. Diagrams

```mermaid
flowchart TD
  F[FROM] --> W[WORKDIR]
  W --> C[COPY]
  C --> R[RUN]
  R --> U[USER]
  U --> E[ENTRYPOINT]
```

The diagram shows the usual instruction order.

```mermaid
sequenceDiagram
  participant B as Builder
  participant I as Image
  B->>I: Execute FROM
  B->>I: Execute COPY
  B->>I: Execute RUN
  I-->>B: Tagged image
```

The sequence shows one build.

## 6. Example

```dockerfile
FROM node:22-alpine

WORKDIR /app
ENV NODE_ENV=production

COPY package.json package-lock.json ./
RUN npm ci --omit=dev

COPY . .

USER node
EXPOSE 3000

ENTRYPOINT ["node"]
CMD ["server.js"]
```

## 7. Procedure

1. Do this: create the files.
   ```bash
   printf 'FROM alpine:3.20\nCMD ["echo","ok"]\n' > Dockerfile
   ```
2. Do this: build **(changes the host)**.
   ```bash
   docker build -t demo:1.0 .
   ```
3. Do this: run it.
   ```bash
   docker run --rm demo:1.0
   ```
   Expected: `ok`.
4. Do this: override `CMD`.
   ```bash
   docker run --rm demo:1.0 echo other
   ```
5. Do this: check the config.
   ```bash
   docker inspect demo:1.0 --format '{{.Config.Cmd}}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `COPY failed` | The file is outside the context or ignored. | Fix the path or `.dockerignore`. |
| Container exits at once | The command ends, or there is no long-running process. | Run the server in the foreground. |
| `permission denied` | Wrong `USER`, or the file mode is wrong. | `chmod +x` and check the user. |
| Signals ignored | Shell form used. | Use the exec form. |
| Build is slow | Bad instruction order. | Copy dependency files first. |

## 9. Best practices

1. Pin the base tag.
2. Use the exec form for `ENTRYPOINT` and `CMD`.
3. Set `WORKDIR` instead of `cd`.
4. Create and switch to a non-root `USER`.
5. Add `HEALTHCHECK` for long-running services.
6. Keep one service per image.

## 10. Related topics

- [Build context and `.dockerignore`](02-build-context-dockerignore.md)
- [Multi-stage builds](03-multi-stage-builds.md)
- [Dockerfile snippets](../cheatsheets/dockerfile-snippets.md)

## 11. Check yourself

1. Which instruction must come first?
2. What does `CMD` do when `docker run` gives a command?
3. Which form passes signals to your process?
4. Which instruction adds files from the host?

<details>
<summary>Answers</summary>

1. `FROM`.
2. `CMD` is replaced by the given command.
3. The exec (JSON) form.
4. `COPY`.

</details>

## 12. Quick reference

```bash
docker build -t app:1.0 .
docker build -f other.Dockerfile -t app:1.0 .
docker run --rm app:1.0
docker inspect app:1.0 --format '{{.Config.Entrypoint}}'
docker history app:1.0
```
