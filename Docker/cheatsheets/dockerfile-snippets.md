---
title: Dockerfile snippets
section: cheatsheets
level: Beginner
docker_version: "28.0"
tags: [docker, cheatsheet, dockerfile]
status: draft
---

# Dockerfile snippets

## 1. Summary

Short, correct Dockerfile patterns. Copy the pattern that matches your language, then change the paths and the versions.

## 2. Instruction index

| Instruction | Use |
|-------------|-----|
| `FROM` | Set the base image. |
| `ARG` | Declare a build argument. |
| `ENV` | Set an environment variable at run time. |
| `WORKDIR` | Set the working directory and create it. |
| `COPY` | Copy files from the build context. |
| `ADD` | Copy files and unpack tar archives. Avoid when `COPY` is enough. |
| `RUN` | Run a command during the build. |
| `CMD` | Default command. Can be replaced at run time. |
| `ENTRYPOINT` | Fixed command. `CMD` becomes its arguments. |
| `EXPOSE` | Document a port. Does not publish it. |
| `VOLUME` | Declare a mount point. |
| `USER` | Set the user for the rest of the build and the run. |
| `LABEL` | Add metadata. |
| `HEALTHCHECK` | Test container health. |
| `SHELL` | Change the shell for `RUN`. |
| `STOPSIGNAL` | Set the stop signal. |
| `ONBUILD` | Run later in a child image. Avoid. |

## 3. Minimal image

```dockerfile
FROM alpine:3.20

RUN apk add --no-cache ca-certificates

COPY app /usr/local/bin/app

USER 65532:65532

ENTRYPOINT ["/usr/local/bin/app"]
```

## 4. Node.js multi-stage

```dockerfile
# syntax=docker/dockerfile:1

FROM node:22-alpine AS deps
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci

FROM node:22-alpine AS build
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .
RUN npm run build

FROM node:22-alpine
WORKDIR /app
ENV NODE_ENV=production
COPY --from=deps /app/node_modules ./node_modules
COPY --from=build /app/dist ./dist
USER node
EXPOSE 3000
CMD ["node", "dist/server.js"]
```

## 5. Python multi-stage

```dockerfile
# syntax=docker/dockerfile:1

FROM python:3.12-slim AS build
WORKDIR /app
ENV PIP_NO_CACHE_DIR=1
COPY requirements.txt .
RUN pip install --prefix=/install -r requirements.txt

FROM python:3.12-slim
WORKDIR /app
COPY --from=build /install /usr/local
COPY . .
RUN useradd --uid 10001 --create-home app
USER app
EXPOSE 8000
CMD ["python", "-m", "app"]
```

## 6. Go static binary

```dockerfile
# syntax=docker/dockerfile:1

FROM golang:1.23 AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN CGO_ENABLED=0 GOOS=linux go build -trimpath -ldflags="-s -w" -o /out/app .

FROM scratch
COPY --from=build /out/app /app
EXPOSE 8080
ENTRYPOINT ["/app"]
```

A `scratch` image has no shell. Use `gcr.io/distroless/static:nonroot` when you need certificates or a user database.

## 7. Java

```dockerfile
# syntax=docker/dockerfile:1

FROM eclipse-temurin:21-jdk AS build
WORKDIR /src
COPY . .
RUN ./mvnw -q package -DskipTests

FROM eclipse-temurin:21-jre
WORKDIR /app
COPY --from=build /src/target/app.jar app.jar
RUN useradd --uid 10001 app
USER app
ENTRYPOINT ["java", "-jar", "app.jar"]
```

## 8. Cache-friendly order

```dockerfile
WORKDIR /app

# 1. Files that change less often
COPY package.json package-lock.json ./
RUN npm ci

# 2. Files that change more often
COPY . .
RUN npm run build
```

Put `COPY` of the lock file before `COPY . .`. A source change then reuses the dependency layer.

## 9. Build arguments and secrets

```dockerfile
ARG NODE_VERSION=22
FROM node:${NODE_VERSION}-alpine

ARG BUILD_DATE
LABEL org.opencontainers.image.created=$BUILD_DATE
```

```dockerfile
# syntax=docker/dockerfile:1
RUN --mount=type=secret,id=npmrc,target=/root/.npmrc \
    npm ci
```

```bash
docker build --secret id=npmrc,src=$HOME/.npmrc -t app:1.0 .
```

Never put a secret in `ARG` or `ENV`. Both stay in the image history.

## 10. Health check

```dockerfile
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
  CMD wget -qO- http://127.0.0.1:8080/healthz || exit 1
```

## 11. Entrypoint and CMD

```dockerfile
ENTRYPOINT ["/app/server"]
CMD ["--port", "8080"]
```

```bash
docker run app:1.0 --port 9000     # CMD replaced
```

Use the exec form with JSON. The shell form runs the command through `/bin/sh -c` and does not pass signals to the application.

## 12. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `COPY failed: no source files` | The path is outside the context or ignored. | Check `.dockerignore` and the build path. |
| Build cache never hits | `COPY . .` comes before the dependency install. | Copy the lock file first. |
| Image is 1 GB | The build tools stay in the final stage. | Use a multi-stage build. |
| Container stops at once | The main process runs in the background or exits. | Run the process in the foreground. |
| `permission denied` at start | The binary is not executable, or the user cannot read it. | Run `chmod +x` and check `USER`. |
| Signals do not reach the app | Shell form used for `ENTRYPOINT`. | Use the exec form. |

## 13. Best practices

- Start with `# syntax=docker/dockerfile:1` to pin the frontend.
- Pin the base image tag. Use a digest for full reproducibility.
- Merge `RUN` steps and clean the package cache in the same step.
- Add `USER` before the last `COPY` when the files do not need root.
- Use `.dockerignore` for `.git`, `node_modules`, and build output.
- Use `--mount=type=cache` for package managers.

## 14. Related topics

- [Dockerfile basics](../02-building/01-dockerfile-basics.md)
- [Multi-stage builds](../02-building/03-multi-stage-builds.md)
- [Build context and `.dockerignore`](../02-building/02-build-context-dockerignore.md)
- [`docker` CLI reference](docker-cli.md)
