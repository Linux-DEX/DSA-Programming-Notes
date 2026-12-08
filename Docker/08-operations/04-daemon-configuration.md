---
title: Daemon configuration
section: 08-operations
level: Intermediate
docker_version: "28.0"
tags: [docker, operations, daemon, daemon.json]
status: draft
---

# Daemon configuration

## 1. Summary

`/etc/docker/daemon.json` sets the daemon options: data root, log driver, registry mirrors, insecure registries, and the listen address. Restart the daemon to apply a change. The file must be valid JSON.

## 2. Why it matters

A log rotation fault fills the disk. A missing registry mirror slows every pull. A wrong `data-root` moves the images and hides them. Test the file before a restart.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`data-root`** | Where images and containers live. |
| **`log-driver`** | Default logging driver. |
| **`log-opts`** | Limits for the log driver. |
| **`registry-mirrors`** | Pull-through cache endpoints. |
| **`insecure-registries`** | Registries without valid TLS. |

## 4. How it works

1. The daemon reads `daemon.json` at start.
2. Flags in the systemd unit override or merge with the file.
3. `systemctl reload docker` applies some settings; most need a restart.
4. A syntax error stops the daemon. Containers keep running.
5. `docker info` shows the effective values.

> **NOTE:** Do not set the same option in `daemon.json` and in `ExecStart` flags. systemd wins and the file value is ignored.

## 5. Diagrams

```mermaid
flowchart TD
  J[daemon.json] --> R[dockerd start]
  R --> L[Log driver]
  R --> D[data-root]
  R --> M[Mirrors]
```

The diagram shows what the file controls.

```mermaid
sequenceDiagram
  participant A as Admin
  participant S as systemd
  participant D as dockerd
  A->>S: restart docker
  S->>D: Start with config
  D-->>A: Running
```

The sequence shows a config change.

## 6. Example

```json
{
  "data-root": "/srv/docker",
  "log-driver": "json-file",
  "log-opts": { "max-size": "50m", "max-file": "5" },
  "registry-mirrors": ["https://mirror.example.com"],
  "live-restore": true
}
```

## 7. Procedure

1. Do this: check the current file.
   ```bash
   sudo cat /etc/docker/daemon.json
   ```
2. Do this: validate the JSON.
   ```bash
   python3 -m json.tool /etc/docker/daemon.json
   ```
3. Do this: restart the daemon **(changes the host)**.
   ```bash
   sudo systemctl restart docker
   ```
4. Do this: check the result.
   ```bash
   docker info --format '{{.DockerRootDir}} {{.LoggingDriver}}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Daemon will not start | Invalid JSON. | Validate the file and fix the syntax. |
| Images are missing | `data-root` changed. | Move the old data, or revert the value. |
| Log files are still huge | `log-opts` applies only to new containers. | Recreate the containers. |
| File value is ignored | The same flag is in the systemd unit. | Remove one of the two. |

## 9. Best practices

1. Keep the file in version control.
2. Set log rotation on every host.
3. Use a mirror in large clusters.
4. Set `live-restore` so containers survive a daemon restart.
5. Validate the JSON before a restart.

## 10. Related topics

- [Docker Engine](../01-architecture/01-docker-engine.md)
- [Logs, exec, copy](../04-containers/03-logs-exec-cp.md)
- [Registries and Harbor](../09-ecosystem/01-registries-harbor.md)

## 11. Check yourself

1. Which file sets the daemon options?
2. Which key sets the storage directory?
3. Which key limits log size?

<details>
<summary>Answers</summary>

1. `/etc/docker/daemon.json`.
2. `data-root`.
3. `log-opts` with `max-size` and `max-file`.

</details>

## 12. Quick reference

```bash
sudo cat /etc/docker/daemon.json
python3 -m json.tool /etc/docker/daemon.json
sudo systemctl restart docker
docker info --format '{{.DockerRootDir}}'
docker info --format '{{.LoggingDriver}}'
```
