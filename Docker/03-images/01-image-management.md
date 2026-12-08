---
title: Image management
section: 03-images
level: Beginner
docker_version: "28.0"
tags: [docker, images, tags, digests]
status: draft
---

# Image management

## 1. Summary

You list, inspect, tag, save, load, and remove images with `docker image` commands. A tag is a moving name. A digest is a fixed hash. `docker images` reads the local store only. It does not contact a registry.

## 2. Why it matters

A wrong tag gives the wrong code. `latest` changes under you. A digest never changes. Disk use grows quietly until the host fills. These commands prevent both faults.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Tag** | A name for one image version, for example `app:1.0`. |
| **Digest** | `sha256:...`, the immutable identity of a manifest. |
| **Dangling image** | An image with no tag, shown as `<none>`. |
| **Repository** | One name with many tags in a registry. |
| **`save`/`load`** | Move an image as a tar file. |

## 4. How it works

1. `docker images` reads the image metadata from the daemon.
2. `docker tag` adds another name to the same image ID.
3. `docker pull nginx:1.27` resolves the tag to a digest.
4. `docker inspect` shows both the repo digests and the image ID.
5. `docker rmi` removes a tag, then the image when no tag and no container use it.

> **NOTE:** `docker pull` on a moving tag keeps the old image as `<none>` when the tag moves. Prune those images regularly.

## 5. Diagrams

```mermaid
flowchart TD
  T[Tag 1.0] --> ID[Image ID]
  T2[Tag latest] --> ID
  ID --> D[Digest]
  D --> REG[Registry]
```

The diagram shows that several tags point to one image.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: docker tag app:1.0 app:stable
  D-->>U: New tag, same image
  U->>D: docker rmi app:1.0
  D-->>U: Tag removed
```

The sequence shows tag removal without image removal.

## 6. Example

```bash
docker pull nginx:1.27
docker tag nginx:1.27 registry.example.com/base/nginx:1.27
docker image inspect nginx:1.27 --format '{{index .RepoDigests 0}}'
docker rmi registry.example.com/base/nginx:1.27
```

## 7. Procedure

1. Do this: list the images.
   ```bash
   docker images
   ```
2. Do this: show the digest of one image.
   ```bash
   docker inspect nginx:1.27 --format '{{index .RepoDigests 0}}'
   ```
3. Do this: add a tag **(changes the host)**.
   ```bash
   docker tag nginx:1.27 nginx:prod
   ```
4. Do this: remove the tag **(changes the host)**.
   ```bash
   docker rmi nginx:prod
   ```
5. Do this: find unused images.
   ```bash
   docker images --filter dangling=true
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `No such image` | Wrong name, tag, or registry. | Run `docker images` and check the name. |
| `image is being used by running container` | A container holds the image. | Remove the container first. |
| Image shows `<none>` | The tag moved or was removed. | Prune it, or re-tag by ID. |
| Disk is full of images | Old tags and build cache. | Run `docker image prune -a`. |

## 9. Best practices

1. Pin production images by digest.
2. Use semantic tags: `1.27`, `1.27.3`, not only `latest`.
3. Tag with the commit SHA in CI.
4. Prune dangling images in a scheduled job.
5. Keep one naming rule across every repository.

## 10. Related topics

- [Push and pull](02-push-pull.md)
- [Images and layers](../01-architecture/03-images-and-layers.md)
- [Cleanup and prune](../08-operations/03-cleanup-prune.md)

## 11. Check yourself

1. Which value never changes, the tag or the digest?
2. Which command adds a second name to an image?
3. What does `<none>` mean?
4. Which command shows unused images?

<details>
<summary>Answers</summary>

1. The digest.
2. `docker tag`.
3. The image has no tag.
4. `docker images --filter dangling=true`.

</details>

## 12. Quick reference

```bash
docker images
docker tag SRC DST
docker inspect IMG --format '{{index .RepoDigests 0}}'
docker rmi IMG
docker image prune -a
docker save -o img.tar IMG && docker load -i img.tar
```
