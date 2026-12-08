---
title: Logs, exec, copy
section: 04-containers
level: Beginner
docker_version: "28.0"
tags: [docker, containers, logs, exec]
status: draft
---

# Logs, exec, copy

## 1. Summary

`docker logs` prints the stdout and stderr of PID 1. `docker exec` runs another process inside a running container. `docker cp` moves files between the host and the container.

## 2. Why it matters

These three commands are the first tools of every container investigation. They show the error, let you look inside, and get a file out for analysis.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`logs`** | Output of PID 1, plus stderr. |
| **`exec`** | A new process in the running container. |
| **`cp`** | File copy between host and container. |
| **`.log` driver** | The default logging driver, JSON files on disk. |

## 4. How it works

1. The daemon writes container output to the configured log driver.
2. `docker logs` reads that store. It does not read files inside the container.
3. `docker exec` asks `containerd` to start a process in the existing namespaces.
4. `docker cp` copies through the daemon, not through the network.

> **NOTE:** Files written to a log file inside the container do not appear in `docker logs`. Log to stdout and stderr.

## 5. Diagrams

```mermaid
flowchart TD
  P[PID 1] --> L[Log driver]
  L --> F[JSON files]
  F --> CL[docker logs]
```

The diagram shows where log output is stored.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  participant C as Container
  U->>D: docker exec -it c sh
  D->>C: New process
  C-->>U: Shell
```

The sequence shows the extra process.

## 6. Example

```bash
docker logs -f --tail=100 --timestamps web
docker exec -u 0 web id
docker exec web sh -c 'cat /etc/os-release'
docker cp web:/var/log/app.log ./app.log
docker cp ./index.html web:/usr/share/nginx/html/
```

## 7. Procedure

1. Do this: read the last lines.
   ```bash
   docker logs --tail=50 web
   ```
2. Do this: follow the output.
   ```bash
   docker logs -f web
   ```
3. Do this: check the container user.
   ```bash
   docker exec web id
   ```
4. Do this: copy a file out.
   ```bash
   docker cp web:/etc/nginx/nginx.conf ./nginx.conf
   ```
5. Do this: check the log file size.
   ```bash
   sudo du -sh /var/lib/docker/containers/*/*-json.log | head
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `docker logs` is empty | The app writes to a file, not stdout. | Log to stdout, or read the file. |
| `exec: "bash": not found` | The image has no bash. | Use `sh`, or `docker debug`. |
| `container is not running` | The container exited. | Start it, or read the logs. |
| Disk grows without limit | No log rotation. | Set `max-size` and `max-file` in `daemon.json`. |

## 9. Best practices

1. Log to stdout and stderr.
2. Use JSON logs with one event per line.
3. Limit log size in the daemon config.
4. Use `--tail` in scripts, not full logs.
5. Do not install debug tools in production images. Use an ephemeral debug container.

## 10. Related topics

- [Troubleshooting](../08-operations/02-troubleshooting.md)
- [Daemon configuration](../08-operations/04-daemon-configuration.md)
- [`docker` CLI reference](../cheatsheets/docker-cli.md)

## 11. Check yourself

1. Which streams does `docker logs` show?
2. Which flag follows new output?
3. Which command runs a process in a live container?
4. Where do container logs go by default?

<details>
<summary>Answers</summary>

1. stdout and stderr of PID 1.
2. `-f`.
3. `docker exec`.
4. JSON files under `/var/lib/docker/containers`.

</details>

## 12. Quick reference

```bash
docker logs --tail=100 -f --timestamps c
docker logs --since=10m c
docker exec -it c sh
docker exec -u 0 c id
docker cp c:/path ./path
docker top c
```
