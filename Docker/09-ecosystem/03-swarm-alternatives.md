---
title: Swarm and alternatives
section: 09-ecosystem
level: Intermediate
docker_version: "28.0"
tags: [docker, ecosystem, swarm, podman]
status: draft
---

# Swarm and alternatives

## 1. Summary

Docker Swarm runs containers on several hosts with `docker service` and `docker stack`. It is built into the engine. Kubernetes is the larger alternative. Podman, containerd, and nerdctl run OCI images without the Docker daemon.

## 2. Why it matters

Swarm is simple and it is already installed. That makes it useful for small internal stacks. For a large platform, Kubernetes has more features and more support. Choose with the size and the team in mind, not with fashion.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Manager** | A node that runs the Swarm control plane. |
| **Worker** | A node that runs tasks. |
| **Service** | A desired number of tasks. |
| **Task** | One container in a service. |
| **Podman** | A daemonless container engine. |

## 4. How it works

1. `docker swarm init` makes the first manager and prints a join token.
2. A worker joins with `docker swarm join --token`.
3. `docker service create` stores the desired state in the raft log.
4. Managers schedule tasks onto workers.
5. A failed task is replaced to keep the replica count.

Podman runs containers as a normal user and uses `systemd` units for services. It has no daemon socket.

> **NOTE:** Swarm mode is in maintenance. It still works in Docker 28, but it gets few new features. Do not plan a new large platform on it.

## 5. Diagrams

```mermaid
flowchart TD
  M[Manager] --> W1[Worker 1]
  M --> W2[Worker 2]
  W1 --> T1[Task]
  W2 --> T2[Task]
```

The diagram shows managers and workers.

```mermaid
sequenceDiagram
  participant U as User
  participant M as Manager
  participant W as Worker
  U->>M: service create
  M->>W: Schedule task
  W-->>M: Running
```

The sequence shows one scheduled task.

## 6. Example

```bash
docker swarm init --advertise-addr 10.0.0.10
docker node ls
docker service create --name web --replicas 3 --publish 80:80 nginx:1.27
docker service scale web=5
docker service ps web
```

## 7. Procedure

1. Do this: create a Swarm **(changes the host)**.
   ```bash
   docker swarm init
   ```
2. Do this: read the join token.
   ```bash
   docker swarm join-token worker
   ```
3. Do this: create a service **(changes the cluster)**.
   ```bash
   docker service create --name web --replicas 2 -p 8080:80 nginx:1.27
   ```
4. Do this: check the tasks.
   ```bash
   docker service ps web
   ```
5. Do this: remove the service and leave **(changes the cluster)**.
   ```bash
   docker service rm web
   docker swarm leave --force
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `This node is not a swarm manager` | Wrong node or Swarm is off. | Run `docker swarm init`, or use a manager. |
| Task restarts in a loop | The image or the command fails. | Run `docker service logs <service>`. |
| Port not reachable | The routing mesh has no healthy task. | Check `docker service ps`. |
| Podman cannot bind port 80 | Rootless mode cannot bind low ports. | Use a high port, or set `net.ipv4.ip_unprivileged_port_start`. |

## 9. Best practices

1. Use an odd number of managers, three or five.
2. Keep the join token secret.
3. Use `docker stack` with a Compose file for multi-service apps.
4. Pin image digests in services.
5. For a new platform, compare Kubernetes, Nomad, and managed services first.

## 10. Related topics

- [Host, none, overlay, macvlan](../06-networking/04-host-none-overlay.md)
- [Registries and Harbor](01-registries-harbor.md)
- [Kubernetes notes](../../Kubernetes/README.md)

## 11. Check yourself

1. Which command starts a Swarm?
2. Which object keeps a replica count in Swarm?
3. Which engine runs containers without a daemon?

<details>
<summary>Answers</summary>

1. `docker swarm init`.
2. A service.
3. Podman.

</details>

## 12. Quick reference

```bash
docker swarm init
docker swarm join-token worker
docker node ls
docker service create --replicas 3 --publish 80:80 nginx:1.27
docker service ps web
docker service logs -f web
docker swarm leave --force
```
