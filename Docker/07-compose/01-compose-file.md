---
title: compose.yaml
section: 07-compose
level: Beginner
docker_version: "28.0"
tags: [docker, compose, yaml]
status: draft
---

# compose.yaml

## 1. Summary

`compose.yaml` declares services, networks, and volumes for one application. Each service becomes one container. Compose creates a network and attaches every service to it. The file has no `version` key in Compose v2.

## 2. Why it matters

One file replaces a long `docker run` command list. It records the port mappings, the environment, and the dependencies of the stack. The same file runs on a laptop and in CI.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Service** | One container definition, for example `web`. |
| **Project** | The group of containers from one file. |
| **`build`** | Build an image from a Dockerfile. |
| **`image`** | The image to run or to tag the build. |
| **`depends_on`** | Start order, not readiness. |

## 4. How it works

1. `docker compose up` reads `compose.yaml`.
2. It creates the project network `<project>_default`.
3. It builds or pulls each image.
4. It creates and starts the containers in dependency order.
5. It names containers `<project>-<service>-1`.

> **NOTE:** Compose v2 uses `docker compose` (a plugin). The old `docker-compose` binary is v1 and is end of life.

## 5. Diagrams

```mermaid
flowchart TD
  F[compose.yaml] --> P[Project]
  P --> N[default network]
  N --> W[web]
  N --> D[db]
  P --> V[volumes]
```

The diagram shows one file becoming a stack.

```mermaid
sequenceDiagram
  participant U as User
  participant C as Compose
  C->>C: Read file
  C->>U: Build and start
  C-->>U: Services up
```

The sequence shows one `up`.

## 6. Example

```yaml
services:
  web:
    build: .
    ports:
      - "127.0.0.1:8080:80"
    environment:
      DATABASE_URL: postgres://app:secret@db:5432/app
    depends_on:
      db:
        condition: service_healthy

  db:
    image: postgres:16
    environment:
      POSTGRES_PASSWORD: secret
    volumes:
      - pgdata:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 5s
      retries: 5

volumes:
  pgdata:
```

## 7. Procedure

1. Do this: validate the file.
   ```bash
   docker compose config
   ```
2. Do this: start the stack **(changes the host)**.
   ```bash
   docker compose up -d
   ```
3. Do this: list the containers.
   ```bash
   docker compose ps
   ```
4. Do this: stop and remove it **(changes the host)**.
   ```bash
   docker compose down
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `services must be a mapping` | Wrong indentation. | Fix the YAML and run `compose config`. |
| Port conflict | Old containers still run. | Run `docker compose down` first. |
| `build` fails | Wrong build context. | Check the `build` path. |
| Data lost on `down` | No named volume. | Declare a volume and mount it. |

## 9. Best practices

1. Name volumes explicitly.
2. Use `depends_on` with `condition: service_healthy`.
3. Keep secrets in `.env`, not in the file.
4. Pin image tags.
5. Validate with `docker compose config` in CI.

## 10. Related topics

- [Compose commands](02-compose-commands.md)
- [Variables and profiles](03-env-and-profiles.md)
- [Dependencies and health checks](04-dependencies-healthchecks.md)

## 11. Check yourself

1. Which key must be at the top level?
2. Which network does Compose create by default?
3. Does `depends_on` wait for readiness?

<details>
<summary>Answers</summary>

1. `services`.
2. `<project>_default`.
3. No, unless you add `condition: service_healthy`.

</details>

## 12. Quick reference

```bash
docker compose config
docker compose up -d
docker compose ps
docker compose down
docker compose down -v
```
