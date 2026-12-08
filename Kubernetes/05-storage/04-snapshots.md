---
title: Volume snapshots
section: 05-storage
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, storage, snapshots, backup]
status: draft
---

# Volume snapshots

## 1. Summary

A `VolumeSnapshot` records the state of a volume at one moment. The snapshot API uses custom resources, not the core API. The CSI driver makes the actual copy.

## 2. Why it matters

A claim protects data from a pod restart, not from a mistake. A bad migration or a delete destroys the data. A snapshot gives a fast point in time to restore. It is the base of most backup tools for Kubernetes storage.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`VolumeSnapshotContent`** | The cluster-scoped object that refers to the real snapshot. |
| **`VolumeSnapshot`** | The namespaced request for a snapshot. |
| **`VolumeSnapshotClass`** | The class that sets the driver and the deletion policy. |
| **Snapshot controller** | The component that binds snapshots and contents. |
| **Restore** | The new claim that is filled from a snapshot. |
| **Consistency** | The rule that the application data must follow at the moment of the copy. |

## 4. How it works

You create a `VolumeSnapshot` that names a claim and a class. The snapshot controller creates a `VolumeSnapshotContent` and calls the CSI driver.

The driver writes the snapshot to the storage system. When it completes, the object shows `readyToUse: true`.

To restore, you create a claim with `dataSource` set to the snapshot. The provisioner creates a new volume and fills it from the snapshot.

The `deletionPolicy` of the class decides what happens when the snapshot object is deleted: `Delete` removes the storage copy, `Retain` keeps it.

> **WARNING:** A snapshot of a running database can be inconsistent. Quiesce the application or use its own backup tool for a clean copy.

> **NOTE:** The snapshot CRDs and the snapshot controller are not part of the core API. Install them before you use these objects.

## 5. Diagrams

```mermaid
flowchart TD
  PVC[Claim] --> VS[VolumeSnapshot]
  VS --> VSC[SnapshotContent]
  VSC --> CSI[CSI driver]
  CSI --> STORE[(Storage copy)]
  STORE --> NEW[Restored claim]
```

The diagram shows the objects from a live claim to a restored claim.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant SC as Snapshot controller
  participant DR as CSI driver
  U->>SC: Create VolumeSnapshot
  SC->>DR: CreateSnapshot
  DR-->>SC: Ready
  SC-->>U: readyToUse true
```

The sequence shows the calls that make a snapshot ready.

## 6. Example

```yaml
apiVersion: snapshot.storage.k8s.io/v1
kind: VolumeSnapshotClass
metadata:
  name: fast-snap
driver: ebs.csi.aws.com           # Must match the StorageClass driver
deletionPolicy: Retain            # Keep the copy when the object is deleted
---
apiVersion: snapshot.storage.k8s.io/v1
kind: VolumeSnapshot
metadata:
  name: db-data-2026-12-08
  namespace: default
spec:
  volumeSnapshotClassName: fast-snap
  source:
    persistentVolumeClaimName: db-data   # Source claim
---
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: db-data-restored
spec:
  storageClassName: fast-ssd
  accessModes:
    - ReadWriteOnce
  resources:
    requests:
      storage: 50Gi
  dataSource:
    kind: VolumeSnapshot             # Restore from the snapshot
    name: db-data-2026-12-08
    apiGroup: snapshot.storage.k8s.io
```

## 7. Procedure

1. Do this: check that the snapshot CRDs exist.
   ```bash
   kubectl get crd | grep snapshot
   ```
   Expected output includes `volumesnapshotclasses`, `volumesnapshots`, and `volumesnapshotcontents`.
2. Do this: create the snapshot (changes the cluster).
   ```bash
   kubectl apply -f snapshot.yaml
   ```
   Expected output:
   ```
   volumesnapshot.snapshot.storage.k8s.io/db-data-2026-12-08 created
   ```
3. Do this: wait for the ready flag.
   ```bash
   kubectl get volumesnapshot db-data-2026-12-08
   ```
   Expected output: `READYTOUSE` is `true`.
4. Do this: create the restored claim (changes the cluster).
   ```bash
   kubectl apply -f restore.yaml
   ```
5. Do this: check the restored claim.
   ```bash
   kubectl get pvc db-data-restored
   ```
   Expected output: `STATUS` is `Bound`.
6. Do this: mount the restored claim in a test pod and check the files.
   ```bash
   kubectl run check --rm -it --image=busybox:1.36 --restart=Never \
     --overrides='{"spec":{"containers":[{"name":"check","image":"busybox:1.36","command":["ls","/data"],"volumeMounts":[{"name":"d","mountPath":"/data"}]}],"volumes":[{"name":"d","persistentVolumeClaim":{"claimName":"db-data-restored"}}]}}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `READYTOUSE` stays false | Driver or controller is missing | Check the controller log and the events. |
| Restore claim is `Pending` | The driver of the class differs | Use a class with the same driver. |
| Snapshot is inconsistent | The application was writing | Quiesce it before the snapshot. |
| Content stays after delete | `deletionPolicy: Retain` | Delete the content object too. |
| `snapshot controller not found` | CRDs are missing | Install the snapshot CRDs and controller. |

## 9. Best practices

1. Take snapshots on a schedule with a `CronJob`.
2. Quiesce the database, or use its native backup.
3. Keep `Retain` for important copies.
4. Test a restore on a schedule.
5. Store one copy outside the cluster.

## 10. Related topics

- [PersistentVolume and PersistentVolumeClaim](02-pv-pvc.md)
- [StorageClass and CSI](03-storageclass-csi.md)
- [Backup and upgrade](../08-operations/04-backup-upgrade.md)
- [Jobs and CronJobs](../02-workloads/06-jobs-cronjobs.md)

## 11. Check yourself

1. Which object holds the real snapshot reference?
2. Which field restores a claim from a snapshot?
3. What does `deletionPolicy: Retain` keep?
4. Why is a snapshot of a running database risky?
5. Which component calls the CSI driver?

<details>
<summary>Answers</summary>

1. `VolumeSnapshotContent`.
2. `dataSource`.
3. The storage copy, after the object is deleted.
4. The files can be mid-write and inconsistent.
5. The snapshot controller.

</details>

## 12. Quick reference

```bash
kubectl get volumesnapshot -A              # Snapshots
kubectl describe volumesnapshot snap       # Status and events
kubectl get volumesnapshotcontent          # Contents
kubectl get volumesnapshotclass            # Classes
kubectl delete volumesnapshot snap         # Remove (changes the cluster)
```

| Field | Meaning |
|-------|---------|
| `source.persistentVolumeClaimName` | Source claim |
| `volumeSnapshotClassName` | Driver and policy |
| `status.readyToUse` | Copy is complete |
| `dataSource.kind` | `VolumeSnapshot` for a restore |
