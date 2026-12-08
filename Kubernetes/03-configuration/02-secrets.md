---
title: Secrets
section: 03-configuration
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, configuration, secrets, security]
status: draft
---

# Secrets

## 1. Summary

A `Secret` stores small sensitive values such as passwords, tokens, and keys. Kubernetes keeps the values in base64. Encryption at rest, RBAC, and careful mounting make a `Secret` safer than a `ConfigMap`.

## 2. Why it matters

Applications need credentials to reach databases and APIs. A credential in an image or a `ConfigMap` leaks to anyone who can read the object. A `Secret` adds a separate access path and a place for encryption. You must also protect it, because base64 is not encryption.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`data`** | The field for base64 values. |
| **`stringData`** | The write-only field for plain strings. |
| **Encryption at rest** | Storage-level encryption of `Secret` values in `etcd`. |
| **`imagePullSecrets`** | Registry credentials for a pod. |
| **Projected volume** | A volume built from several sources. |
| **`Secret` store CSI driver** | A driver that mounts values from an external store. |

## 4. How it works

You write values in `stringData` or in base64 under `data`. The API server converts `stringData` to `data` and stores the object.

The kubelet reads the object through the API server. For a volume mount, it writes one file for each key with mode `0644` by default.

For an environment variable, the value is fixed when the container starts. A change needs a pod restart.

Encryption at rest needs the `EncryptionConfiguration` on the API server. Without it, the values are only base64 in `etcd`.

> **WARNING:** Base64 is not encryption. Do not commit `Secret` manifests with real values to Git. Use `SealedSecret`, SOPS, or an external store.

> **NOTE:** By default, a `Secret` is not encrypted on disk. Confirm the API server configuration before you claim encryption.

## 5. Diagrams

```mermaid
flowchart TD
  S[Secret] --> API[API server]
  API --> E[(etcd encrypted)]
  API --> K[Kubelet]
  K --> F[Files in pod]
  K --> ENV[Env vars]
```

The diagram shows the two ways that a pod receives a `Secret` value.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant A as API server
  participant E as etcd
  participant K as Kubelet
  U->>A: Create Secret
  A->>E: Store encrypted
  K->>A: Read Secret
  A-->>K: Decoded data
  K->>K: Mount files
```

The sequence shows that the kubelet receives the decoded value.

## 6. Example

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: db-creds
type: Opaque                   # Generic key-value secret
stringData:                    # API server converts this to data
  username: app
  password: change-me
---
apiVersion: v1
kind: Pod
metadata:
  name: api
spec:
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
      env:
        - name: DB_PASSWORD
          valueFrom:
            secretKeyRef:
              name: db-creds
              key: password    # One key, one variable
      volumeMounts:
        - name: creds
          mountPath: /etc/creds
          readOnly: true
  volumes:
    - name: creds
      secret:
        secretName: db-creds   # Each key becomes a file
        defaultMode: 0400      # Owner read only
```

## 7. Procedure

1. Do this: create a `Secret` from literals (changes the cluster).
   ```bash
   kubectl create secret generic db-creds \
     --from-literal=username=app \
     --from-literal=password='change-me'
   ```
   Expected output:
   ```
   secret/db-creds created
   ```
2. Do this: list the keys without the values.
   ```bash
   kubectl describe secret db-creds
   ```
   Expected output:
   ```
   Data
   ====
   password:  9 bytes
   username:  3 bytes
   ```
3. Do this: read one value in base64.
   ```bash
   kubectl get secret db-creds -o jsonpath='{.data.username}' | base64 -d
   ```
4. Do this: create a registry `Secret` (changes the cluster).
   ```bash
   kubectl create secret docker-registry regcred \
     --docker-server=registry.example.com \
     --docker-username=user \
     --docker-password=pass
   ```
5. Do this: check the pid inside the pod.
   ```bash
   kubectl exec api -- ls -l /etc/creds
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pod is `CreateContainerConfigError` | A key or the `Secret` is missing | Create it or mark the reference `optional`. |
| `ImagePullBackOff` with 401 | Missing or wrong pull `Secret` | Recreate `regcred` and set `imagePullSecrets`. |
| Value has a trailing newline | The file was created with `echo` | Use `printf` or `--from-file`. |
| Secret is readable by all pods | RBAC is too broad | Limit `get` and `list` on `secrets`. |
| Old value after a change | Env vars are fixed at start | Restart the pod. |

## 9. Best practices

1. Turn on encryption at rest for `Secret` objects.
2. Restrict `get`, `list`, and `watch` on `secrets` with RBAC.
3. Mount values as files with mode `0400`.
4. Keep real values out of Git.
5. Rotate credentials on a schedule.

## 10. Related topics

- [ConfigMaps](01-configmaps.md)
- [Authentication and RBAC](../07-security/01-authn-authz-rbac.md)
- [Admission and supply chain](../07-security/04-admission-secrets-supply-chain.md)
- [Pod security and context](../07-security/03-pod-security-context.md)

## 11. Check yourself

1. What encoding does `data` use?
2. Which field accepts plain strings?
3. What must the API server have for encryption at rest?
4. Why is base64 not protection?
5. Which mode should a mounted `Secret` file use?

<details>
<summary>Answers</summary>

1. Base64.
2. `stringData`.
3. An `EncryptionConfiguration`.
4. Anyone can decode base64 without a key.
5. `0400`, owner read only.

</details>

## 12. Quick reference

```bash
kubectl create secret generic s --from-literal=k=v     # Generic
kubectl create secret docker-registry r --docker-server=... --docker-username=... --docker-password=...
kubectl get secret s -o jsonpath='{.data.k}' | base64 -d
kubectl describe secret s                              # Keys and sizes
kubectl get secrets -A                                 # Audit access
```

| Field | Meaning |
|-------|---------|
| `data` | Base64 values |
| `stringData` | Plain values on write |
| `type` | `Opaque`, `kubernetes.io/dockerconfigjson`, `kubernetes.io/tls` |
| `secretName` | Volume source |
| `imagePullSecrets` | Registry credentials |
