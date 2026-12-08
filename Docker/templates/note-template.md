---
title:
section:
level:
docker_version:
tags: [docker]
status: draft
---

# Title

## 1. Summary

## 2. Why it matters

## 3. Key terms
| Term | Meaning |
|------|---------|

## 4. How it works

## 5. Diagrams

```mermaid
flowchart TD
  A[Start] --> B[End]
```

Read the diagram from top to bottom.

```mermaid
sequenceDiagram
  participant C as Client
  participant D as Daemon
  C->>D: Request
  D-->>C: Result
```

The sequence shows one request.

## 6. Example

```dockerfile
FROM alpine:3.20
CMD ["echo", "hello"]
```

## 7. Procedure

1. Do this: build the image (changes the host).
   ```bash
   docker build -t example:1.0 .
   ```
2. Do this: check the result.
   ```bash
   docker images example
   ```

## 8. Common faults
| Symptom | Cause | Remedy |
|---------|-------|--------|

## 9. Best practices

## 10. Related topics

## 11. Check yourself

1. Question one?
2. Question two?

<details>
<summary>Answers</summary>

1. Answer one.
2. Answer two.

</details>

## 12. Quick reference
