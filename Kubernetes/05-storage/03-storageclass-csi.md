---
title: StorageClass and CSI
section: 05-storage
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, storage, storageclass, csi]
status: draft
---

# StorageClass and CSI

## 1. Summary

A `StorageClass` describes how to create storage. A CSI driver connects the cluster to a storage system. Together they create volumes on demand, without a manual `PersistentVolume`.

## 2. Why it matters

Manual volumes do not scale. A `StorageClass` lets a claim create its own volume and lets a `StatefulSet` give each pod storage. The class also sets the parameters that decide performance, zone, and encryption.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`StorageClass`** | A template for volume provisioning. |
| **Provisioner** | The driver that creates the volume. |
| **CSI** | Container Storage Interface: the plugin standard. |
| **`reclaimPolicy`** | The action when a claim is released. |
| **`allowVolumeExpansion`** | A flag that permits claim growth. |
| **`volumeBindingMode`** | `Immediate` or `WaitForFirstConsumer`. |
| **Default class** | The class that an annotation marks as default. |

## 4. How it works

A claim without a class name gets the default class. The class names a provisioner and a set of parameters.

The external provisioner watches for claims. It calls the CSI driver to create a volume with the requested size and parameters.

The CSI controller then attaches the volume to the node and the kubelet mounts it in the pod. These are separate CSI calls: create, attach, and mount.

`WaitForFirstConsumer` delays creation until a pod uses the claim. This lets the driver choose the zone of the node, which matters for zonal disks.

> **NOTE:** The `kubernetes.io/` provisioner names are deprecated in favor of CSI driver names such as `ebs.csi.aws.com`. Check your provider documentation.

## 5. Diagrams

```mermaid
flowchart TD
  PVC[Claim] --> SC[StorageClass]
  SC --> P[CSI provisioner]
  P --> D[CSI driver]
  D --> V[New volume]
  V --> N[Node attach]
  N --> POD[Pod mount]
```

The diagram shows the path from a claim to a mounted volume.

```mermaid
sequenceDiagram
  participant PVC as Claim
  participant PR as Provisioner
  participant DR as CSI driver
  participant N as Node
  PVC->>PR: New bound request
  PR->>DR: CreateVolume
  DR-->>PR: Volume ID
  PR->>N: ControllerPublish
  N->>N: NodeStage and mount
```

The sequence shows the three CSI steps for one claim.

## 6. Example

```yaml
apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata:
  name: fast-ssd
  annotations:
    storageclass.kubernetes.io/is-default-class: "false"   # Not the default
provisioner: ebs.csi.aws.com        # CSI driver name
parameters:
  type: gp3                         # Volume type in the backend
  encrypted: "true"                 # Encryption at the storage layer
reclaimPolicy: Delete               # Remove the volume with the claim
allowVolumeExpansion: true          # Permit size growth
volumeBindingMode: WaitForFirstConsumer   # Choose the zone at schedule time
---
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: db-data
spec:
  storageClassName: fast-ssd
  accessModes:
    - ReadWriteOnce
  resources:
    requests:
      storage: 50Gi
```

## 7. Procedure

1. Do this: list the classes.
   ```bash
   kubectl get storageclass
   ```
   Expected output: the name, the provisioner, and a `(default)` mark on one class.
2. Do this: create the class (changes the cluster). Create it from the manifest above, with the driver that your cluster provides.
   ```bash
   kubectl apply -f storageclass.yaml
   ```
   Expected output:
   ```
   storageclass.storage.k8s.io/fast-ssd created
   ```
3. Do this: create the claim (changes the cluster).
   ```bash
   kubectl apply -f pvc.yaml
   ```
4. Do this: check the CSI driver pods.
   ```bash
   kubectl get pods -n kube-system | grep -i csi
   ```
5. Do this: expand the claim (changes the cluster).
   ```bash
   kubectl patch pvc db-data -p '{"spec":{"resources":{"requests":{"storage":"80Gi"}}}}'
   kubectl get pvc db-data -w
   ```
6. Do this: read the CSI objects.
   ```bash
   kubectl get csidriver,csistoragecapacity -A
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Claim stays `Pending` | The provisioner is not running | Check the CSI controller pods. |
| `failed to provision` event | Bad parameters or a quota limit | Read the event and the driver log. |
| Volume is in the wrong zone | `Immediate` binding | Use `WaitForFirstConsumer`. |
| Expansion fails | `allowVolumeExpansion` is false | Recreate the class with the flag. |
| `Multi-Attach` error | The volume is still attached to an old node | Detach it or delete the stale pod. |

## 9. Best practices

1. Set one default class for the cluster.
2. Use `WaitForFirstConsumer` for zonal storage.
3. Enable expansion before you need it.
4. Encrypt volumes at the storage layer.
5. Run CSI controllers with two replicas.

## 10. Related topics

- [PersistentVolume and PersistentVolumeClaim](02-pv-pvc.md)
- [Snapshots](04-snapshots.md)
- [Volumes](01-volumes.md)

## 11. Check yourself

1. Which object creates volumes on demand?
2. What does the `provisioner` field name?
3. Which binding mode delays creation until a pod needs the volume?
4. Which field allows claim growth?
5. Which CSI call attaches a volume to a node?

<details>
<summary>Answers</summary>

1. A `StorageClass`.
2. The CSI driver that creates the volume.
3. `WaitForFirstConsumer`.
4. `allowVolumeExpansion`.
5. `ControllerPublish`.

</details>

## 12. Quick reference

```bash
kubectl get storageclass                   # Classes
kubectl get sc fast-ssd -o yaml            # Parameters
kubectl get csidriver                      # Installed drivers
kubectl get pvc -o wide                    # Bound class
kubectl describe pvc data                  # Provision events
```

| Field | Values |
|-------|--------|
| `reclaimPolicy` | `Delete` or `Retain` |
| `volumeBindingMode` | `Immediate` or `WaitForFirstConsumer` |
| `allowVolumeExpansion` | `true` or `false` |
| `mountOptions` | Driver-specific list |
