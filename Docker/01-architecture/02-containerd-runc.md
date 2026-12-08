---
title: containerd and runc
section: 01-architecture
level: Intermediate
docker_version: "28.0"
tags: [docker, architecture, containerd, runc, oci]
status: draft
---

# containerd and runc

## 1. Summary

`containerd` is the container runtime. It pulls images, manages snapshots, and starts containers. `runc` is the low-level tool that creates the process. `runc` reads an OCI bundle and applies namespaces and `cgroups`. Then it exits and the process continues.

## 2. Why it matters

Most "container will not start" faults come from this layer: a bad image, a missing runtime binary, a `cgroups` limit, or a permission fault. `docker info` and the daemon log show the real error from `containerd`.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **OCI** | The Open Container Initiative standard for images and runtimes. |
| **Snapshotter** | The `containerd` component that stores layers, for example `overlayfs`. |
| **Task** | One running process in `containerd`. |
| **Bundle** | The directory with `config.json` and the root filesystem for `runc`. |
| **Shim** | A small process that keeps the container alive after `runc` exits. |

## 4. How it works

1. The daemon sends a create request to `containerd`.
2. `containerd` unpacks the image layers into a snapshot.
3. It writes `config.json` with the OCI spec.
4. It calls `runc` to create and start the process.
5. `runc` exits. The `containerd` shim becomes the parent of PID 1.
6. `containerd` reports the exit code.

Because a shim holds the process, the daemon can restart without killing containers. This is the reason containers survive `systemctl restart docker` when a restart policy is set.

> **NOTE:** You can use `ctr` and `nerdctl` to talk to `containerd` directly. The image and container namespaces differ from the Docker view. Do not mix the two in scripts.

## 5. Diagrams

```mermaid
flowchart TD
  DD[dockerd] --> CD[containerd]
  CD --> SH[shim]
  SH --> RC[runc]
  RC --> P[PID 1]
```

The diagram shows who owns the process after the start.

```mermaid
sequenceDiagram
  participant D as dockerd
  participant N as containerd
  participant R as runc
  D->>N: Create task
  N->>R: Start bundle
  R-->>N: Exit 0
  N-->>D: Running
```

The sequence shows that `runc` exits after the start.

## 6. Example

A minimal OCI config, produced by `runc spec`:

```json
{
  "ociVersion": "1.1.0",
  "process": {
    "args": ["/bin/sh"],
    "cwd": "/",
    "user": { "uid": 0, "gid": 0 }
  },
  "root": { "path": "rootfs", "readonly": true }
}
```

## 7. Procedure

1. Do this: show the runtime versions.
   ```bash
   docker info --format '{{.ServerVersion}}'
   docker info | grep -i runtime
   ```
2. Do this: list the `containerd` containers.
   ```bash
   sudo ctr -n moby containers list
   ```
3. Do this: inspect a container task.
   ```bash
   sudo ctr -n moby tasks list
   ```
4. Do this: read the shim processes.
   ```bash
   ps -ef | grep containerd-shim
   ```
5. Do this: clean a stuck task **(changes the host)**.
   ```bash
   sudo ctr -n moby tasks kill <id>
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `failed to create task: ... no such file` | The snapshot is gone or the image is broken. | Pull the image again and recreate the container. |
| Container is `Created` and never starts | Runtime error before `exec`. | Read the daemon log for the `containerd` error. |
| `OCI runtime create failed` | Bad entrypoint, missing binary, or a bad mount. | Test the command in `docker run --rm IMAGE sh`. |
| Orphan shim processes | Daemon or runtime crash. | Restart `containerd`, then remove dead containers. |
| `cgroup` errors on start | Limits exceed the host or the parent `cgroup`. | Lower the limits and retry. |

## 9. Best practices

1. Keep `containerd` and `runc` at the versions shipped with Docker.
2. Check the daemon log first. It shows the `containerd` error.
3. Do not edit `/var/lib/containerd` by hand.
4. Use `docker` for daily work. Use `ctr` only for runtime faults.
5. Restart `containerd` only during a maintenance window.

## 10. Related topics

- [Docker Engine](01-docker-engine.md)
- [Images and layers](03-images-and-layers.md)
- [Troubleshooting](../08-operations/02-troubleshooting.md)

## 11. Check yourself

1. Which component writes the OCI bundle?
2. Which process becomes the parent of PID 1 after the start?
3. Which command lists the `containerd` tasks?
4. Why do containers survive a daemon restart?

<details>
<summary>Answers</summary>

1. `containerd`.
2. The `containerd` shim.
3. `sudo ctr -n moby tasks list`.
4. The shim keeps the process, and a restart policy starts it again.

</details>

## 12. Quick reference

```bash
docker info | grep -i runtime
sudo ctr -n moby containers list
sudo ctr -n moby tasks list
ps -ef | grep containerd-shim
sudo journalctl -u containerd -n 50
```
