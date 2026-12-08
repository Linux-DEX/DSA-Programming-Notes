---
title: docker CLI essentials
section: 08-operations
level: Beginner
docker_version: "28.0"
tags: [docker, operations, cli]
status: draft
---

# docker CLI essentials

## 1. Summary

Daily Docker work uses about ten commands. `run`, `ps`, `logs`, `exec`, `inspect`, `build`, `push`, `compose`, `system df`, and `prune` cover almost every task.

## 2. Why it matters

Speed during an incident depends on knowing the flag. A wrong flag sends the work to the wrong object. This page groups the commands by task.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`-a`** | Show all, including stopped containers. |
| **`-q`** | Print IDs only. |
| **`-f`** | Follow, or force, depending on the command. |
| **`--format`** | Go template for the output. |

## 4. How it works

1. The client builds a request from the object and the flags.
2. The daemon returns JSON or a stream.
3. The client formats the result as a table, JSON, or a template.
4. `-q` gives IDs, which you can pass to other commands.
5. `docker system df` shows where the disk space goes.

> **NOTE:** The client version and the server version can differ by one minor release. A larger gap gives `unknown flag` or missing fields.

## 5. Diagrams

```mermaid
flowchart TD
  Q[Question] --> C{Command}
  C --> R[run]
  C --> P[ps]
  C --> L[logs]
  C --> I[inspect]
```

The diagram maps a need to a command.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: ps -q
  D-->>U: IDs
  U->>D: rm those IDs
```

The sequence shows ID chaining.

## 6. Example

```bash
docker ps -aq | xargs -r docker rm
docker images -q --filter dangling=true | xargs -r docker rmi
docker inspect -f '{{.Name}} {{.State.Status}}' $(docker ps -aq)
```

## 7. Procedure

1. Do this: list the running containers.
   ```bash
   docker ps
   ```
2. Do this: list everything.
   ```bash
   docker ps -a
   ```
3. Do this: read the state of one container.
   ```bash
   docker inspect -f '{{.State.Status}}' web
   ```
4. Do this: read the disk use.
   ```bash
   docker system df
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `unknown flag` | Client and server mismatch. | Update the client. |
| Command acts on all containers | Missing name. | Add the name or the filter. |
| Output is cut | Table width. | Use `--format json`. |
| `permission denied` | Socket access. | Add the user to the `docker` group. |

## 9. Best practices

1. Use names in scripts.
2. Use `-q` with `xargs -r`.
3. Use `--format` for stable output.
4. Run `system df` before a prune.
5. Keep `docker --help` close.

## 10. Related topics

- [Troubleshooting](02-troubleshooting.md)
- [Cleanup and prune](03-cleanup-prune.md)
- [`docker` CLI reference](../cheatsheets/docker-cli.md)

## 11. Check yourself

1. Which flag prints IDs only?
2. Which command shows disk use?
3. Which command shows the state of one container?

<details>
<summary>Answers</summary>

1. `-q`.
2. `docker system df`.
3. `docker inspect`.

</details>

## 12. Quick reference

```bash
docker ps -a
docker ps -q
docker logs -f c
docker exec -it c sh
docker inspect c
docker system df
```
