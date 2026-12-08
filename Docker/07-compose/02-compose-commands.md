---
title: Compose commands
section: 07-compose
level: Beginner
docker_version: "28.0"
tags: [docker, compose, cli]
status: draft
---

# Compose commands

## 1. Summary

`docker compose` has one subcommand per lifecycle step: `up`, `ps`, `logs`, `exec`, `restart`, `down`. Flags select one service, the whole project, or a file.

## 2. Why it matters

Compose commands act on the whole project. A wrong flag stops every service. `down -v` deletes the data volumes. You must know the scope before you type.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`-f`** | Use this Compose file. |
| **`-p`** | Project name. |
| **`--profile`** | Enable services in a profile. |
| **`--scale`** | Number of containers for a service. |

## 4. How it works

1. Compose reads the file, the `.env` file, and the flags.
2. It computes the project name (directory name by default).
3. It compares the desired state with the running containers.
4. It creates, recreates, or removes containers to match.
5. `up` recreates a service only when its config or image changed.

> **NOTE:** `--build` forces a rebuild. Without it, `up` reuses the existing image even when the source changed.

## 5. Diagrams

```mermaid
flowchart TD
  F[File] --> P[Project]
  P --> U[up]
  P --> L[logs]
  P --> D[down]
```

The diagram shows the commands on one project.

```mermaid
sequenceDiagram
  participant U as User
  participant C as Compose
  U->>C: compose up -d
  C-->>U: Containers started
  U->>C: compose down
  C-->>U: Containers removed
```

The sequence shows one full cycle.

## 6. Example

```bash
docker compose -f compose.yaml -p shop up -d --build
docker compose ps
docker compose logs -f --tail=50 web
docker compose exec web sh
docker compose down -v
```

## 7. Procedure

1. Do this: start the stack **(changes the host)**.
   ```bash
   docker compose up -d
   ```
2. Do this: check the state.
   ```bash
   docker compose ps
   ```
3. Do this: rebuild one service **(changes the host)**.
   ```bash
   docker compose up -d --build web
   ```
4. Do this: stop everything **(changes the host)**.
   ```bash
   docker compose down
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `no such service` | Wrong name or profile. | Run `docker compose config --services`. |
| Change does not apply | `up` reused the image. | Add `--build`. |
| Port already in use | Old project still runs. | `docker compose down`. |
| Data gone | `down -v`. | Remove `-v`, or restore from backup. |

## 9. Best practices

1. Use `-p` in CI to avoid name collisions.
2. Add `--build` after a Dockerfile change.
3. Use `logs -f --tail` for incidents.
4. Use `down` without `-v` unless you want to delete data.
5. Keep `compose.yaml` in the repository.

## 10. Related topics

- [`compose.yaml`](01-compose-file.md)
- [Variables and profiles](03-env-and-profiles.md)
- [`docker` CLI reference](../cheatsheets/docker-cli.md)

## 11. Check yourself

1. Which command rebuilds before start?
2. Which flag deletes volumes on `down`?
3. Which command lists the services in the file?

<details>
<summary>Answers</summary>

1. `docker compose up -d --build`.
2. `-v`.
3. `docker compose config --services`.

</details>

## 12. Quick reference

```bash
docker compose up -d
docker compose up -d --build web
docker compose ps
docker compose logs -f web
docker compose exec web sh
docker compose down -v
```
