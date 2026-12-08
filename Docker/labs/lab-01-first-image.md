---
title: "Lab 01: first image"
section: labs
level: Beginner
docker_version: "28.0"
tags: [docker, lab, build]
status: draft
---

# Lab 01: first image

## 1. Summary

Build a small web image. Run it. Publish a port. Change a file and rebuild. Then remove everything you created.

Time: about 20 minutes. All steps run on one host. Steps that change the host are marked.

## 2. What you need

| Item | Check |
|------|-------|
| Docker Engine 28 or Docker Desktop | `docker version` |
| BuildKit | `docker buildx version` |
| A terminal | Any shell |
| A free host port | 8080 in this lab |

## 3. Files

Create one directory and two files:

```bash
mkdir -p ~/docker-lab/app && cd ~/docker-lab/app
```

`Dockerfile`:

```dockerfile
# syntax=docker/dockerfile:1
FROM nginx:1.27-alpine

COPY index.html /usr/share/nginx/html/index.html

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=3s \
  CMD wget -qO- http://127.0.0.1/ >/dev/null || exit 1
```

`index.html`:

```html
<!doctype html>
<html lang="en">
  <head><meta charset="utf-8"><title>Lab 01</title></head>
  <body><h1>Version 1</h1></body>
</html>
```

`.dockerignore`:

```
.git
*.log
node_modules
```

## 4. Procedure

1. Do this: check the daemon.
   ```bash
   docker version
   ```
   Expected: a `Server` section with a version.
2. Do this: build the image **(changes the host)**.
   ```bash
   docker build -t lab-web:1.0 .
   ```
   Expected: a final line with `naming to docker.io/library/lab-web:1.0`.
3. Do this: list the image.
   ```bash
   docker images lab-web
   ```
4. Do this: run the container **(changes the host)**.
   ```bash
   docker run -d --name lab-web -p 8080:80 lab-web:1.0
   ```
5. Do this: test the response.
   ```bash
   curl -s http://127.0.0.1:8080
   ```
   Expected: `<h1>Version 1</h1>`.
6. Do this: read the logs.
   ```bash
   docker logs lab-web
   ```
7. Do this: open a shell in the container.
   ```bash
   docker exec -it lab-web sh
   ```
   Then run `ls /usr/share/nginx/html` and exit.
8. Do this: change the text in `index.html` to `Version 2`.
9. Do this: rebuild and replace the container **(changes the host)**.
   ```bash
   docker build -t lab-web:2.0 .
   docker rm -f lab-web
   docker run -d --name lab-web -p 8080:80 lab-web:2.0
   curl -s http://127.0.0.1:8080
   ```
   Expected: `<h1>Version 2</h1>`.
10. Do this: check the health status.
    ```bash
    docker inspect -f '{{.State.Health.Status}}' lab-web
    ```
    Expected: `healthy` after about 30 seconds.
11. Do this: read the layer history.
    ```bash
    docker history lab-web:2.0
    ```
12. Do this: clean up **(changes the host)**.
    ```bash
    docker rm -f lab-web
    docker rmi lab-web:1.0 lab-web:2.0
    ```

## 5. What you learned

- `FROM` sets the base. `COPY` adds your file.
- `-p 8080:80` maps a host port to a container port.
- `-d` runs the container in the background.
- A rebuild makes a new image. The old container keeps the old image until you replace it.
- `docker history` shows which instruction made each layer.

## 6. Variations

- Add `USER nginx` before `EXPOSE` and rebuild. Check that the container still starts.
- Add `--build-arg` and an `ARG` instruction for the version text.
- Add a `.dockerignore` entry for `Dockerfile` and compare the build time.
- Use `docker buildx build --platform linux/arm64 -t lab-web:arm64 .` on an `amd64` host. Then inspect the result with `docker buildx imagetools inspect`.

## 7. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `port is already allocated` | Port 8080 is in use. | Use `-p 8081:80`. |
| `curl: (7) Failed to connect` | The container stopped. | Run `docker ps -a` and read `docker logs`. |
| Page shows the old text | The old container still runs. | Remove the old container and start the new image. |
| `permission denied` on the socket | The user is not in the `docker` group. | Use `sudo`, or add the user to the group. |
| Build sends 2 GB of context | No `.dockerignore`. | Add `.dockerignore` and rebuild. |

## 8. Cleanup check

```bash
docker ps -a | grep lab-web        # Must print nothing
docker images | grep lab-web       # Must print nothing
docker system df                   # Check the space you use
```

## 9. Related topics

- [Dockerfile basics](../02-building/01-dockerfile-basics.md)
- [Build context and `.dockerignore`](../02-building/02-build-context-dockerignore.md)
- [`docker run` flags](../04-containers/02-run-flags.md)
- [Bridge and port publishing](../06-networking/02-bridge-port-publishing.md)
- [`docker` CLI reference](../cheatsheets/docker-cli.md)
