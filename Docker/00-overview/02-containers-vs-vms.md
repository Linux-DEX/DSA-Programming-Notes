---
title: Containers and virtual machines
section: 00-overview
level: Beginner
docker_version: "28.0"
tags: [docker, overview, virtualization]
status: draft
---

# Containers and virtual machines

## 1. Summary

A virtual machine runs a full operating system on virtual hardware. A container runs one process on the host kernel. A container starts in under a second. A virtual machine starts in seconds or minutes. Both isolate workloads. They isolate at different levels.

## 2. Why it matters

The choice changes density, boot time, and isolation. Containers give high density and fast start. Virtual machines give a stronger security boundary and a different kernel.

Most teams use both. Containers run the application. Virtual machines run the nodes that host the containers.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Hypervisor** | Software that runs virtual machines, for example KVM. |
| **Guest OS** | The operating system inside a virtual machine. |
| **Namespace** | A kernel feature that hides resources from a process. |
| **`cgroups`** | A kernel feature that limits resources for a process group. |
| **Kernel** | The core of the operating system. |
| **Density** | The number of workloads on one host. |

## 4. How it works

A container uses Linux namespaces for isolation:

| Namespace | Isolates |
|-----------|----------|
| `pid` | Process IDs |
| `net` | Network interfaces and ports |
| `mnt` | Mount points |
| `uts` | Hostname |
| `ipc` | Shared memory |
| `user` | User and group IDs |
| `cgroup` | `cgroup` view |

`cgroups` limit CPU, memory, and I/O. The kernel is shared. A kernel fault affects every container on the host.

A virtual machine has its own kernel. A kernel fault stays inside the guest. The cost is a full boot and more memory.

> **NOTE:** Docker Desktop on macOS and Windows runs a Linux virtual machine. Containers on those hosts are Linux containers inside that virtual machine.

## 5. Diagrams

```mermaid
flowchart TD
  subgraph VM[Virtual machine]
    A[App] --> B[Guest OS]
    B --> H[Hypervisor]
  end
  subgraph CT[Containers]
    C[App] --> E[Shared kernel]
  end
  H --> HW[Host hardware]
  E --> HW
```

The diagram compares the two stacks on one host.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Docker
  participant K as Kernel
  U->>D: docker run
  D->>K: clone with namespaces
  K-->>D: PIDs
  D-->>U: Running
```

The sequence shows that no operating system boots.

## 6. Example

```bash
# Container: shares the host kernel
docker run --rm alpine:3.20 uname -r

# The output matches the host kernel version
uname -r
```

## 7. Procedure

1. Do this: read the host kernel version.
   ```bash
   uname -r
   ```
2. Do this: read the kernel version inside a container.
   ```bash
   docker run --rm alpine:3.20 uname -r
   ```
3. Do this: compare the two values. They must match.
4. Do this: count the processes in a container **(changes the host)**.
   ```bash
   docker run -d --name p1 alpine:3.20 sleep 300
   docker exec p1 ps -ef
   ```
   Expected: `sleep` is PID 1.
5. Do this: remove the container **(changes the host)**.
   ```bash
   docker rm -f p1
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Container needs a different kernel version | Containers share the host kernel. | Use a virtual machine, or a newer host. |
| A host kernel update breaks containers | All containers use that kernel. | Test the kernel update on a canary host. |
| Low density on virtual machines | Each guest runs a full OS. | Move stateless services to containers. |
| Container has no `systemd` | Containers run one process. | Run the process directly, or use an init. |

## 9. Best practices

1. Run one main process per container.
2. Set memory and CPU limits.
3. Do not run untrusted code in a shared-kernel container without extra isolation.
4. Use `--user` and a read-only root filesystem where possible.
5. For a hard boundary, use a virtual machine or a sandboxed runtime.

## 10. Related topics

- [What is Docker](01-what-is-docker.md)
- [`containerd` and `runc`](../01-architecture/02-containerd-runc.md)
- [Resource limits](../04-containers/04-resource-limits.md)

## 11. Check yourself

1. Which kernel does a container use?
2. Which two kernel features give container isolation?
3. Which command shows the kernel version inside a container?
4. Why does a virtual machine need more memory than a container?

<details>
<summary>Answers</summary>

1. The host kernel.
2. Namespaces and `cgroups`.
3. `docker run --rm alpine:3.20 uname -r`.
4. Each guest runs a full operating system with its own kernel.

</details>

## 12. Quick reference

```bash
uname -r                                  # Host kernel
docker run --rm alpine:3.20 uname -r      # Container kernel
docker run --rm -it alpine:3.20 ps -ef    # Processes in the container
docker stats --no-stream                  # Memory and CPU per container
```
