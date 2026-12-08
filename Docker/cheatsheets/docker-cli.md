---
title: docker CLI full command reference
section: cheatsheets
level: Beginner
docker_version: "28.0"
tags: [docker, cheatsheet, cli, reference]
status: draft
---

# docker CLI full command reference

## 1. Summary

This page lists every `docker` command and the usual flags. Each entry gives the command and one short example. Commands that change the host or the registry are marked **(changes the host)**.

## 2. How to read this page

The general form is:

```bash
docker <object> <command> [options] [arguments]
```

- `<object>` is the thing to manage: `container`, `image`, `network`, `volume`, `system`, and others.
- `<command>` is the verb: `ls`, `inspect`, `rm`, `prune`.
- Short forms exist for the common objects, for example `docker ps` for `docker container ls`.

Get help for any command:

```bash
docker --help
docker run --help
docker image --help
```

## 3. Global options

| Option | Meaning |
|--------|---------|
| `--config` | Client configuration directory. Default is `~/.docker`. |
| `--context` | Use this context, for example `--context remote`. |
| `-H`, `--host` | Daemon socket, for example `unix:///var/run/docker.sock`. |
| `-l`, `--log-level` | `debug`, `info`, `warn`, `error`. |
| `--tls`, `--tlscacert`, `--tlscert`, `--tlskey` | TLS for a remote daemon. |
| `--debug` | Short form of `--log-level=debug`. |
| `--version` | Client and server version. |

## 4. Command index

| Command | Purpose |
|---------|---------|
| `attach` | Attach the terminal to a running container. |
| `build` | Build an image from a Dockerfile. |
| `builder` | Manage build caches and builders. |
| `commit` | Create an image from a container. |
| `compose` | Run Compose v2 commands. |
| `container` | Manage containers. |
| `context` | Manage client contexts. |
| `cp` | Copy files between host and container. |
| `create` | Create a container without starting it. |
| `diff` | Show filesystem changes in a container. |
| `events` | Stream daemon events. |
| `exec` | Run a command in a running container. |
| `export` | Export a container filesystem as a tar file. |
| `history` | Show the layers of an image. |
| `image` | Manage images. |
| `images` | List images. |
| `import` | Create an image from a tar file. |
| `info` | Show daemon information. |
| `inspect` | Show the full JSON of an object. |
| `kill` | Send a signal to a container. |
| `load` | Load an image from a tar file. |
| `login`, `logout` | Sign in and out of a registry. |
| `logs` | Print container logs. |
| `manifest` | Manage manifest lists for several platforms. |
| `network` | Manage networks. |
| `node` | Manage Swarm nodes. |
| `pause`, `unpause` | Freeze and resume container processes. |
| `plugin` | Manage CLI and engine plugins. |
| `port` | Show the published ports of a container. |
| `ps` | List containers. |
| `pull`, `push` | Download and upload images. |
| `rename` | Rename a container. |
| `restart` | Restart one or more containers. |
| `rm` | Remove containers. |
| `rmi` | Remove images. |
| `run` | Create and start a container. |
| `save` | Save an image to a tar file. |
| `search` | Search a registry. |
| `secret` | Manage Swarm secrets. |
| `service` | Manage Swarm services. |
| `stack` | Deploy a Compose file to Swarm. |
| `start`, `stop` | Start and stop containers. |
| `stats` | Stream live resource use. |
| `swarm` | Manage the Swarm mode. |
| `system` | Daemon information, disk use, prune. |
| `tag` | Add a tag to an image. |
| `top` | Show the processes of a container. |
| `trust` | Manage image signing with DCT. |
| `update` | Change the limits or restart policy of a container. |
| `version` | Show client and server version. |
| `volume` | Manage volumes. |
| `wait` | Wait for a container to stop. |

## 5. Containers

```bash
docker run nginx:1.27                                  # Foreground
docker run -d --name web -p 8080:80 nginx:1.27         # Background, port
docker run --rm -it alpine:3.20 sh                     # Throw-away shell
docker run --name web --restart unless-stopped -d nginx:1.27
docker create --name web nginx:1.27                    # Create only
docker start web && docker stop web
docker restart web
docker kill -s SIGTERM web
docker pause web && docker unpause web
docker wait web                                        # Block until stop
docker ps                                              # Running only
docker ps -a --format 'table {{.Names}}\t{{.Status}}\t{{.Ports}}'
docker ps -q | xargs docker stop                        # Stop all running
docker inspect web                                     # Full JSON
docker inspect -f '{{.State.Status}}' web
docker logs -f --tail=100 web
docker logs --since=10m web
docker exec -it web sh
docker exec -u 0 web id                                # As root
docker attach web                                      # Attach to PID 1
docker cp web:/etc/nginx/nginx.conf ./nginx.conf
docker cp ./index.html web:/usr/share/nginx/html/
docker diff web                                        # Changed files
docker top web
docker port web
docker stats --no-stream
docker update --cpus=1 --memory=512m web
docker rename old new
docker commit web myimage:1.0                          # Snapshot, avoid in builds
docker export web > web.tar
docker rm -f web                                       # Stop and remove
docker container prune                                 # Remove stopped
```

## 6. Images

```bash
docker build -t app:1.0 .                              # Build
docker build -f docker/Dockerfile -t app:1.0 .
docker build --build-arg VERSION=1.0 -t app:1.0 .
docker build --no-cache -t app:1.0 .
docker build --platform linux/amd64 -t app:1.0 .
docker buildx build --platform linux/amd64,linux/arm64 -t app:1.0 --push .
docker images
docker images --filter dangling=true
docker image ls --format '{{.Repository}}:{{.Tag}} {{.Size}}'
docker pull nginx:1.27
docker pull nginx@sha256:0d17b565c37bcbd895e9d92315a05c1c3c9a29f762b011a10c54a66cd53c9b31
docker push registry.example.com/team/app:1.0
docker tag app:1.0 registry.example.com/team/app:1.0
docker rmi app:1.0                                     # Remove a tag or image
docker image prune -a                                  # Remove unused images
docker history app:1.0                                 # Layer sizes
docker inspect app:1.0
docker save -o app.tar app:1.0
docker load -i app.tar
docker import rootfs.tar app:1.0
docker search nginx
docker manifest inspect nginx:1.27                     # Platforms in the list
```

## 7. Registries

```bash
docker login                                                 # Docker Hub
docker login registry.example.com -u user
docker logout
docker search --limit 10 postgres
docker pull ghcr.io/owner/app:1.0
docker tag app:1.0 ghcr.io/owner/app:1.0
docker push ghcr.io/owner/app:1.0
docker buildx imagetools inspect ghcr.io/owner/app:1.0
```

Store the password in the keychain, not in a script. Use a token, not your account password.

## 8. Networks

```bash
docker network ls
docker network create app-net
docker network create --subnet 10.10.0.0/16 app-net
docker network create --driver overlay --attachable swarm-net
docker network inspect app-net
docker network connect app-net web
docker network disconnect app-net web
docker network rm app-net
docker network prune
docker run -d --network app-net --name db postgres:16
```

Drivers: `bridge` (default), `host`, `none`, `overlay`, `macvlan`, `ipvlan`.

## 9. Volumes and mounts

```bash
docker volume ls
docker volume create data
docker volume inspect data
docker volume rm data
docker volume prune
docker run -v data:/var/lib/postgresql/data postgres:16      # Named volume
docker run -v /srv/site:/usr/share/nginx/html:ro nginx:1.27  # Bind mount
docker run --mount type=bind,src=/srv/site,dst=/usr/share/nginx/html,readonly nginx:1.27
docker run --tmpfs /tmp:size=64m alpine:3.20                 # Memory only
docker run --mount type=volume,src=data,dst=/data,volume-subpath=pg postgres:16
```

## 10. System and cleanup

```bash
docker info
docker version
docker system df                                      # Disk use by type
docker system df -v                                   # Per object
docker system events                                  # Live event stream
docker system prune                                   # Stopped, unused, dangling
docker system prune -a --volumes                      # All unused (changes the host)
docker container prune
docker image prune
docker volume prune
docker network prune
docker builder prune                                  # Build cache
docker buildx prune --all
```

## 11. Contexts and the daemon

```bash
docker context ls
docker context create remote --docker host=ssh://user@host
docker context use remote
docker context inspect remote
docker context rm remote
docker -H ssh://user@host ps                          # One-off
docker system dial-stdio                              # Raw socket proxy
```

```bash
sudo systemctl status docker
sudo systemctl restart docker
sudo journalctl -u docker --since "10 min ago"
```

## 12. Compose v2

```bash
docker compose up -d
docker compose up -d --build
docker compose ps
docker compose logs -f web
docker compose exec web sh
docker compose run --rm web sh
docker compose config                                  # Render the file
docker compose down                                    # Stop and remove
docker compose down -v                                 # Also remove volumes
docker compose pull
docker compose build
docker compose restart web
docker compose stop
docker compose top
docker compose images
```

Full command list: see [`../07-compose/02-compose-commands.md`](../07-compose/02-compose-commands.md).

## 13. Swarm (optional)

```bash
docker swarm init
docker swarm join-token worker
docker node ls
docker node update --availability drain node-1
docker service create --replicas 3 --publish 80:80 nginx:1.27
docker service ls
docker service scale web=5
docker service update --image nginx:1.27.1 web
docker service logs -f web
docker stack deploy -c compose.yaml app
docker stack rm app
docker swarm leave --force
```

## 14. Output and formatting

```bash
--format '{{.Names}}\t{{.Status}}'                # Go template
--filter status=exited                             # Container filter
--filter dangling=true                             # Image filter
-q                                                  # IDs only
--no-trunc                                          # Full IDs
-f '{{json .}}'                                     # JSON per line
docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' web
docker ps --format json                             # JSON lines
```

## 15. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Cannot connect to the Docker daemon` | Daemon is stopped, or the socket is not readable. | Start the daemon, or add your user to the `docker` group. |
| `permission denied` on `docker.sock` | The user is not in the `docker` group. | Run `sudo usermod -aG docker $USER` and sign in again. |
| `port is already allocated` | Another process holds the host port. | Find it with `lsof -i :8080` and change the mapping. |
| `no space left on device` | Images, build cache, or volumes fill the disk. | Run `docker system df` and then prune. |
| `manifest unknown` | The tag does not exist in the registry. | Run `docker manifest inspect` or `docker pull` with another tag. |
| `pull access denied` | The repository is private or the name is wrong. | Run `docker login` and check the name. |
| `executable file not found` | The image has no such binary or no shell. | Use `docker exec` with a binary that exists, or `docker debug`. |
| Build is slow on every run | The cache misses because of a bad instruction order. | Copy the lock file before the source code. |

## 16. Best practices

- Use `-d` and a name for long-running containers.
- Use `--rm` for one-off containers.
- Pin image tags. Do not use `latest` in production.
- Prefer `--mount` over `-v` in scripts. It fails loudly on a missing path.
- Use one user-defined bridge network per application.
- Use volumes for data. Use bind mounts for source code.
- Run `docker system df` before you prune.
- Do not use `docker commit`. Change the Dockerfile instead.

## 17. Related topics

- [`docker` CLI essentials](../08-operations/01-cli-essentials.md)
- [Troubleshooting](../08-operations/02-troubleshooting.md)
- [Cleanup and prune](../08-operations/03-cleanup-prune.md)
- [Dockerfile snippets](dockerfile-snippets.md)
- [Legacy quick command sheet](../Docker-cheat-sheet.md)
