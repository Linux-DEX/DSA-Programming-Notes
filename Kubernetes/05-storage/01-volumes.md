---
title: Volumes
section: 05-storage
level: Beginner
k8s_version: 1.31
tags: [kubernetes, storage, volumes]
status: draft
---

# Volumes

## 1. Summary

A volume is a directory that containers in a pod can mount. A volume lives as long as its pod. The volume type decides where the data lives and what happens when the pod stops.

## 2. Why it matters

A container file system is temporary. A restart loses the files. A volume keeps data across container restarts and shares files between containers. The type also decides if the data survives a pod deletion.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`emptyDir`** | A temporary directory that lives as long as the pod. |
| **`hostPath`** | A directory from the node. |
| **`configMap`** | A volume that contains `ConfigMap` keys as files. |
| **`secret`** | A volume that contains `Secret` keys as files. |
| **`persistentVolumeClaim`** | A volume backed by durable storage. |
| **`subPath`** | A path inside the volume to mount. |
| **Access mode** | `ReadWriteOnce`, `ReadOnlyMany`, `ReadWriteMany`. |

## 4. How it works

The kubelet sets up each volume before it starts the containers. It mounts the volume into the container file system at `volumeMounts[].mountPath`.

An `emptyDir` starts empty. When the pod is removed, the data is deleted. It survives a container restart.

A `hostPath` mounts a node directory. Data stays on that node, and a pod on another node sees different data. This breaks portability and isolation.

A claim volume binds to a `PersistentVolume`, so the data outlives the pod. The `volumeClaimTemplates` field of a `StatefulSet` creates one claim for each pod.

Several containers in one pod can mount the same volume. This is the usual way to share files.

> **WARNING:** Do not use a `hostPath` volume for application data. It ties the pod to one node and gives access to the node file system.

## 5. Diagrams

```mermaid
flowchart TD
  POD[Pod] --> C1[Container 1]
  POD --> C2[Container 2]
  C1 --> V[Volume]
  C2 --> V
  V --> T{Type}
  T --> E[emptyDir temporary]
  T --> H[hostPath node disk]
  T --> P[Claim durable]
```

The diagram shows two containers that share one volume and the three common types.

```mermaid
sequenceDiagram
  participant K as Kubelet
  participant V as Volume
  participant C as Container
  K->>V: Create and mount
  K->>C: Start container
  C->>V: Write file
  C-->>K: Container exit
  K->>C: Restart
  C->>V: File still present
```

The sequence shows that a volume survives a container restart.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: web
spec:
  containers:
    - name: writer
      image: busybox:1.36
      command: ["sh", "-c", "while true; do date > /data/time.txt; sleep 5; done"]
      volumeMounts:
        - name: shared
          mountPath: /data           # Writer writes files here
    - name: reader
      image: nginx:1.27
      volumeMounts:
        - name: shared
          mountPath: /usr/share/nginx/html   # Reader serves files
        - name: config
          mountPath: /etc/nginx/conf.d/default.conf
          subPath: default.conf      # One file, not the whole folder
  volumes:
    - name: shared
      emptyDir: {}                   # Temporary shared directory
    - name: config
      configMap:
        name: nginx-config
```

## 7. Procedure

1. Do this: create the pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
2. Do this: check the mount inside the reader container.
   ```bash
   kubectl exec web -c reader -- cat /usr/share/nginx/html/time.txt
   ```
   Expected output: the current date and time.
3. Do this: restart one container by deleting its pod (changes the cluster).
   ```bash
   kubectl delete pod web
   ```
4. Do this: create a claim volume pod and check the claim.
   ```bash
   kubectl get pvc
   ```
5. Do this: inspect the volume list of the running pod.
   ```bash
   kubectl get pod web -o jsonpath='{.spec.volumes[*].name}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Files are gone after a restart | The container uses its own file system | Add a volume. |
| Two pods see different data | Both use `hostPath` on different nodes | Use a claim. |
| Folder is empty after a mount | The mount hides the image content | Use `subPath` for one file. |
| Permission denied | The volume has the wrong owner | Set `fsGroup` in the pod security context. |
| Claim stays `Pending` | No volume matches the request | Check the `StorageClass` and the size. |

## 9. Best practices

1. Use `emptyDir` for scratch data only.
2. Use a claim for any data that must survive the pod.
3. Avoid `hostPath` except for node agents.
4. Use `subPath` to mount one file without hiding a folder.
5. Set `fsGroup` when a volume needs group access.

## 10. Related topics

- [PersistentVolume and PersistentVolumeClaim](02-pv-pvc.md)
- [StorageClass and CSI](03-storageclass-csi.md)
- [ConfigMaps](../03-configuration/01-configmaps.md)
- [StatefulSet](../02-workloads/04-statefulset.md)

## 11. Check yourself

1. How long does an `emptyDir` volume last?
2. Which type keeps data on one node only?
3. What does `subPath` do?
4. What happens to a claim volume when the pod is deleted?
5. Why is `hostPath` risky?

<details>
<summary>Answers</summary>

1. As long as its pod.
2. `hostPath`.
3. It mounts one path inside the volume, not the whole volume.
4. The volume and its data stay.
5. It ties data to one node and exposes the node file system.

</details>

## 12. Quick reference

```bash
kubectl get pod p -o jsonpath='{.spec.volumes}'
kubectl exec p -- df -h                   # Mounts inside the pod
kubectl describe pod p | grep -A3 Volumes
kubectl get pvc                           # Claims
```

| Volume type | Data persists after pod delete |
|-------------|-------------------------------|
| `emptyDir` | No |
| `hostPath` | On the node, yes |
| `configMap` | No; source object stays |
| `persistentVolumeClaim` | Yes |
