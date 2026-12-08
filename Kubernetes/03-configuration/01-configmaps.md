---
title: ConfigMaps
section: 03-configuration
level: Beginner
k8s_version: 1.31
tags: [kubernetes, configuration, configmap]
status: draft
---

# ConfigMaps

## 1. Summary

A `ConfigMap` stores configuration data as key-value pairs. A pod reads the data as environment variables or as files in a volume. The data is not secret and is not encrypted.

## 2. Why it matters

Configuration must not live in an image. A `ConfigMap` lets one image run in several environments with different settings. It also makes configuration reviewable in Git. A wrong key name or a missing map stops a pod or gives it bad values.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Key** | The name of one data entry. |
| **`data`** | The field for UTF-8 string values. |
| **`binaryData`** | The field for base64 values. |
| **`envFrom`** | The field that imports all keys as environment variables. |
| **`subPath`** | A mount that hides the rest of the volume. |
| **Immutable map** | A map with `immutable: true` that you cannot change. |

## 4. How it works

You create the object in a namespace. A pod then refers to it in three ways: one key as an environment variable, all keys with `envFrom`, or a volume mount.

A volume mount writes one file for each key. The kubelet updates the mounted files when the map changes, after a delay of about one minute.

Environment variables do not change. A pod must restart to see new values.

A map has a limit of 1 MiB. Keys must be valid names or file names.

> **NOTE:** A missing key with `optional: false` blocks the pod start. Use `optional: true` when the value is truly optional.

## 5. Diagrams

```mermaid
flowchart TD
  CM[ConfigMap] --> ENV[Env vars]
  CM --> VOL[Volume files]
  ENV --> POD[Pod restart needed]
  VOL --> POD2[Pod updates files]
```

The diagram shows the two consumption paths and their update behavior.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant A as API server
  participant K as Kubelet
  participant P as Pod
  U->>A: Update ConfigMap
  A->>K: Watch event
  K->>P: Rewrite volume files
  P-->>P: App reloads config
```

The sequence shows that a volume update needs no pod restart.

## 6. Example

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
data:
  LOG_LEVEL: "info"              # Read as an environment variable
  app.properties: |              # Read as a file in a volume
    server.port=8080
    feature.newUi=true
---
apiVersion: v1
kind: Pod
metadata:
  name: api
spec:
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
      envFrom:
        - configMapRef:
            name: app-config      # All keys become env vars
      volumeMounts:
        - name: config
          mountPath: /etc/app     # Each key becomes a file
          readOnly: true
  volumes:
    - name: config
      configMap:
        name: app-config
```

## 7. Procedure

1. Do this: create the map from a file (changes the cluster).
   ```bash
   kubectl create configmap app-config --from-file=app.properties
   ```
   Expected output:
   ```
   configmap/app-config created
   ```
2. Do this: create a map from literals (changes the cluster).
   ```bash
   kubectl create configmap app-config --from-literal=LOG_LEVEL=info
   ```
3. Do this: read the data.
   ```bash
   kubectl get configmap app-config -o yaml
   ```
4. Do this: check that a pod sees the values.
   ```bash
   kubectl exec api -- env | grep LOG_LEVEL
   ```
5. Do this: update one key (changes the cluster).
   ```bash
   kubectl create configmap app-config --from-literal=LOG_LEVEL=debug --dry-run=client -o yaml | kubectl apply -f -
   ```
6. Do this: check the mounted file after about one minute.
   ```bash
   kubectl exec api -- cat /etc/app/app.properties
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pod is `CreateContainerConfigError` | The map or a key is missing | Create the map or set `optional: true`. |
| Env var is empty | Wrong key name | Check `kubectl get cm -o yaml`. |
| File is missing in the volume | The key has no valid file name | Rename the key. |
| Value does not change | The pod reads an environment variable | Restart the pod. |
| Mount hides app files | The mount covers a populated directory | Use `subPath` for one file. |

## 9. Best practices

1. Keep maps small and focused.
2. Prefer volume mounts for values that can change.
3. Set `immutable: true` for maps that must not change.
4. Manage maps with Git and `kubectl apply`.
5. Never put passwords in a `ConfigMap`.

## 10. Related topics

- [Secrets](02-secrets.md)
- [Namespaces, labels, annotations](04-namespaces-labels-annotations.md)
- [Volumes](../05-storage/01-volumes.md)

## 11. Check yourself

1. Which field holds string data?
2. How long does a volume update take?
3. Why do environment variables need a pod restart?
4. What is the size limit of one map?
5. Which field marks a key as optional?

<details>
<summary>Answers</summary>

1. `data`.
2. About one minute, set by the kubelet sync period.
3. The kubelet sets them when the container starts.
4. 1 MiB.
5. `optional` on the reference.

</details>

## 12. Quick reference

```bash
kubectl create configmap c --from-literal=k=v          # Literal
kubectl create configmap c --from-file=app.properties  # File
kubectl create configmap c --from-env-file=.env        # Env file
kubectl get configmap c -o yaml                        # Read
kubectl describe configmap c                           # Keys and size
```

| Reference | Effect |
|-----------|--------|
| `env[].valueFrom.configMapKeyRef` | One key as one env var |
| `envFrom[].configMapRef` | All keys as env vars |
| `volumes[].configMap` | All keys as files |
| `items[]` | Select and rename keys for a volume |
