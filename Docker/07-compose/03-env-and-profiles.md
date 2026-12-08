---
title: Variables and profiles
section: 07-compose
level: Intermediate
docker_version: "28.0"
tags: [docker, compose, env, profiles]
status: draft
---

# Variables and profiles

## 1. Summary

Compose reads variables from the shell and from an `.env` file next to the project. Profiles mark optional services. A service with a profile starts only when the profile is active.

## 2. Why it matters

The same file must run in development and production. Variables change the values. Profiles change the set of services. Hard-coded values and always-on debug services cause leaks and slow starts.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`.env`** | Default variable file for interpolation. |
| **`env_file`** | Extra file that sets container environment. |
| **`${VAR:-default}`** | Interpolation with a default. |
| **Profile** | A named group of optional services. |

## 4. How it works

1. Compose loads `.env` from the project directory.
2. Shell variables take precedence over `.env`.
3. It replaces `${...}` in the file before it starts anything.
4. `env_file` sets variables inside the container, not in the file.
5. `--profile debug` adds services that carry that profile.

> **NOTE:** An `.env` file holds plain text. Do not commit it. Use a secret store or a CI variable for production values.

## 5. Diagrams

```mermaid
flowchart TD
  E[.env] --> I[Interpolation]
  S[Shell] --> I
  I --> F[Resolved file]
  F --> C[Containers]
```

The diagram shows the precedence order.

```mermaid
sequenceDiagram
  participant U as User
  participant C as Compose
  U->>C: up --profile debug
  C->>C: Add debug services
  C-->>U: Stack started
```

The sequence shows profile activation.

## 6. Example

```yaml
services:
  web:
    image: "nginx:${NGINX_TAG:-1.27}"
    env_file: [.env.app]
    ports: ["${WEB_PORT:-8080}:80"]

  admin:
    image: admin:1.0
    profiles: [debug]
```

## 7. Procedure

1. Do this: create the variable file.
   ```bash
   printf 'WEB_PORT=9090\n' > .env
   ```
2. Do this: check the resolved value.
   ```bash
   docker compose config | grep -A3 ports
   ```
3. Do this: start with a profile **(changes the host)**.
   ```bash
   docker compose --profile debug up -d
   ```
4. Do this: stop it **(changes the host)**.
   ```bash
   docker compose --profile debug down
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `variable is not set` warning | No default and no value. | Add `${VAR:-default}`, or set the variable. |
| Container sees the wrong value | Shell variable overrides `.env`. | Check `env | grep VAR`. |
| Service does not start | Profile is not active. | Add `--profile`. |
| Secret is in the image | Value baked at build time. | Pass it at run time with a secret. |

## 9. Best practices

1. Ship an `.env.example`, never the real `.env`.
2. Always give a default in `${VAR:-default}`.
3. Use profiles for debug and test services.
4. Keep production values in the platform secret store.
5. Run `docker compose config` to see the final values.

## 10. Related topics

- [`compose.yaml`](01-compose-file.md)
- [Compose commands](02-compose-commands.md)
- [Image security and scanning](../09-ecosystem/02-image-security-scanning.md)

## 11. Check yourself

1. Which file does Compose read by default?
2. Which value wins, the shell or `.env`?
3. How do you start a service in a profile?

<details>
<summary>Answers</summary>

1. `.env`.
2. The shell.
3. Add `--profile <name>` to the command.

</details>

## 12. Quick reference

```bash
docker compose config
docker compose --profile debug up -d
docker compose --env-file other.env config
printf 'K=V\n' > .env
```
