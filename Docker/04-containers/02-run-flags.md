---
title: docker run flags
section: 04-containers
level: Beginner
docker_version: "28.0"
tags: [docker, containers, run, cli]
status: draft
---

# docker run flags

## 1. Summary

`docker run` creates and starts one container. Flags set the name, ports, mounts, environment, network, user, and limits. Flags on the command line override the image defaults.

## 2. Why it matters

Almost every container fault is a wrong flag: a missing port mapping, a wrong mount path, a missing environment variable, or root instead of a normal user.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`-d`** | Detached: run in the background. |
| **`-p H:C`** | Publish host port `H` to container port `C`. |
| **`-e`** | Set an environment variable. |
| **`--mount`** | Attach a volume or a bind mount. |
| **`--rm`** | Remove the container when it stops. |

## 4. How it works

1. The CLI sends the image and the config to the daemon.
2. The daemon pulls the image if it is missing.
3. It creates the writable layer, the network endpoint, and the mounts.
4. `containerd` starts PID 1 with the flags as the config.
5. With `-d` the client returns the ID. Without `-d` the client attaches to the output.

> **NOTE:** `-p 8080:80` binds `0.0.0.0:8080`. Use `-p 127.0.0.1:8080:80` to keep the port local.

## 5. Diagrams

```mermaid
flowchart TD
  IMG[Image] --> RUN[docker run]
  RUN --> CFG[Flags as config]
  CFG --> NET[Network]
  CFG --> MNT[Mounts]
  CFG --> LIM[Limits]
```

The diagram shows what the flags change.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: run image with flags
  D->>D: Create layers
  D-->>U: Container ID
```

The sequence shows a detached run.

## 6. Example

```bash
docker run -d --name web \
  -p 127.0.0.1:8080:80 \
  -e TZ=UTC \
  --mount type=volume,src=web-data,dst=/data \
  --network app-net \
  --user 1000:1000 \
  --memory 256m --cpus 0.5 \
  --restart unless-stopped \
  nginx:1.27
```

## 7. Procedure

1. Do this: run with a name and a local port **(changes the host)**.
   ```bash
   docker run -d --name web -p 127.0.0.1:8080:80 nginx:1.27
   ```
2. Do this: check the mapping.
   ```bash
   docker port web
   ```
3. Do this: check the effective config.
   ```bash
   docker inspect web --format '{{json .Config.Env}}'
   ```
4. Do this: test the endpoint.
   ```bash
   curl -I http://127.0.0.1:8080
   ```
5. Do this: remove it **(changes the host)**.
   ```bash
   docker rm -f web
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `port is already allocated` | The host port is busy. | Change the host port. |
| App cannot see the file | The mount path is wrong. | Check the target path in the image. |
| `permission denied` on a volume | The container user does not own the files. | Fix ownership, or set `--user`. |
| OOM kill | The memory limit is too low. | Raise `--memory`, or fix the leak. |

## 9. Best practices

1. Always give a name.
2. Bind published ports to `127.0.0.1` unless the service must be public.
3. Use `--mount`, not `-v`, in scripts.
4. Set memory and CPU limits.
5. Use `--rm` for tools.

## 10. Related topics

- [Container lifecycle](01-container-lifecycle.md)
- [Resource limits](04-resource-limits.md)
- [Bridge and port publishing](../06-networking/02-bridge-port-publishing.md)

## 11. Check yourself

1. Which flag runs the container in the background?
2. Which flag publishes a port on loopback only?
3. Which flag sets a memory limit?
4. Which flag removes the container on exit?

<details>
<summary>Answers</summary>

1. `-d`.
2. `-p 127.0.0.1:8080:80`.
3. `--memory`.
4. `--rm`.

</details>

## 12. Quick reference

```bash
docker run -d --name c IMG
docker run -it --rm IMG sh
docker run -p 8080:80 IMG
docker run -e K=V IMG
docker run --mount type=volume,src=v,dst=/data IMG
docker run --memory 256m --cpus 0.5 IMG
```
