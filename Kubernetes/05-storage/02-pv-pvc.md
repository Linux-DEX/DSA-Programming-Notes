---
title: PersistentVolume and PersistentVolumeClaim
section: 05-storage
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, storage, pv, pvc]
status: draft
---

# PersistentVolume and PersistentVolumeClaim

## 1. Summary

A `PersistentVolume` is a piece of storage that exists apart from a pod. A `PersistentVolumeClaim` is a pod request for that storage. The control plane binds a claim to a volume, and the pod mounts the claim.

## 2. Why it matters

Pods come and go; data must stay. The claim separates the application request from the storage detail. A platform team can create volumes, and an application team can claim them without knowing the backend.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`PersistentVolume`** | A cluster-scoped storage object. |
| **`PersistentVolumeClaim`** | A namespaced request for storage. |
| **Binding** | The link between a claim and a volume. |
| **Access mode** | The read and write rules for the volume. |
| **Reclaim policy** | `Retain`, `Delete`, or `Recycle`. |
| **`storageClassName`** | The class that provisions the volume. |
| **`volumeBindingMode`** | `Immediate` or `WaitForFirstConsumer`. |

## 4. How it works

A claim lists the size, the access modes, and optionally a class. The controller looks for a volume that satisfies the request with at least that size.

If a `StorageClass` supports dynamic provisioning, the controller creates a new volume and binds it. The claim then shows `Bound`.

The pod mounts the claim by name. Several pods can use one claim if the access mode and the backend allow it.

The reclaim policy acts when the claim is deleted. `Retain` keeps the volume and its data; `Delete` removes the volume; `Recycle` is deprecated.

A claim cannot shrink. To change the size, you need a new claim, or the class must support expansion.

> **NOTE:** `ReadWriteMany` needs a shared file system such as NFS or CephFS. Block storage usually supports only `ReadWriteOnce`.

## 5. Diagrams

```mermaid
flowchart TD
  PVC[Claim 10Gi] --> B{Bind}
  B --> PV1[PV 20Gi]
  PV1 --> POD[Pod mount]
  SC[StorageClass] --> DYN[Dynamic volume]
  DYN --> B
```

The diagram shows the two bind paths: a static volume and a dynamic one.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant A as API server
  participant C as Controller
  participant S as Storage driver
  U->>A: Create PVC
  A->>C: Watch claim
  C->>S: Provision volume
  S-->>C: Volume ready
  C->>A: Bind claim
```

The sequence shows dynamic provisioning from a claim.

## 6. Example

```yaml
apiVersion: v1
kind: PersistentVolume
metadata:
  name: pv-manual
spec:
  capacity:
    storage: 20Gi                # Size of the volume
  accessModes:
    - ReadWriteOnce              # One node at a time
  persistentVolumeReclaimPolicy: Retain   # Keep data on release
  storageClassName: manual       # Static class name
  hostPath:
    path: /mnt/data              # Test only; use real storage in production
---
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: data
spec:
  accessModes:
    - ReadWriteOnce
  storageClassName: manual       # Must match the volume
  resources:
    requests:
      storage: 10Gi              # Volume must be at least this size
---
apiVersion: v1
kind: Pod
metadata:
  name: app
spec:
  containers:
    - name: app
      image: ghcr.io/example/app:1.0
      volumeMounts:
        - name: data
          mountPath: /var/lib/app
  volumes:
    - name: data
      persistentVolumeClaim:
        claimName: data          # Mount the claim by name
```

## 7. Procedure

1. Do this: create the volume and the claim (changes the cluster).
   ```bash
   kubectl apply -f pv.yaml
   ```
   Expected output:
   ```
   persistentvolume/pv-manual created
   persistentvolumeclaim/data created
   ```
2. Do this: check the bind.
   ```bash
   kubectl get pvc data
   ```
   Expected output:
   ```
   NAME   STATUS   VOLUME      CAPACITY   ACCESS MODES   STORAGECLASS
   data   Bound    pv-manual   20Gi       RWO            manual
   ```
3. Do this: check the volume state.
   ```bash
   kubectl get pv pv-manual
   ```
   Expected output: `STATUS` is `Bound`.
4. Do this: write a test file.
   ```bash
   kubectl exec app -- sh -c 'echo hello > /var/lib/app/test.txt'
   ```
5. Do this: delete the claim and check the reclaim policy (changes the cluster).
   ```bash
   kubectl delete pvc data
   kubectl get pv pv-manual
   ```
   Expected output: `STATUS` is `Released` because of `Retain`.

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Claim stays `Pending` | No volume matches or no class | Check the class, size, and access mode. |
| Claim is `Lost` | The volume was deleted | Recreate the volume and rebind. |
| Pod is stuck at `ContainerCreating` | The volume is on another node | Use `WaitForFirstConsumer`. |
| Write fails with `Permission denied` | Ownership of the file system | Set `fsGroup`. |
| Cannot expand the claim | The class does not allow expansion | Set `allowVolumeExpansion: true`. |

## 9. Best practices

1. Use dynamic provisioning with a `StorageClass`.
2. Set `Retain` for important data.
3. Use `WaitForFirstConsumer` for zonal disks.
4. Set `fsGroup` for group write access.
5. Test the restore of a claim, not only its creation.

## 10. Related topics

- [StorageClass and CSI](03-storageclass-csi.md)
- [Volumes](01-volumes.md)
- [Snapshots](04-snapshots.md)
- [StatefulSet](../02-workloads/04-statefulset.md)

## 11. Check yourself

1. Which object is cluster-scoped?
2. Which reclaim policy keeps the data?
3. Can a claim be larger than the volume?
4. Which access mode allows many nodes to write?
5. What does `WaitForFirstConsumer` delay?

<details>
<summary>Answers</summary>

1. `PersistentVolume`.
2. `Retain`.
3. No; the volume must be at least the claim size.
4. `ReadWriteMany`.
5. The provisioning and binding until a pod needs the volume.

</details>

## 12. Quick reference

```bash
kubectl get pv                            # Volumes
kubectl get pvc                           # Claims
kubectl describe pvc data                 # Events
kubectl patch pvc data -p '{"spec":{"resources":{"requests":{"storage":"20Gi"}}}}'
kubectl get pv pv-manual -o yaml          # Full spec
```

| Access mode | Short | Use |
|-------------|-------|-----|
| `ReadWriteOnce` | RWO | One node |
| `ReadOnlyMany` | ROX | Many nodes, read only |
| `ReadWriteMany` | RWX | Many nodes, read and write |
| `ReadWriteOncePod` | RWOP | One pod |
