---
title: Backup and upgrade
section: 08-operations
level: Advanced
k8s_version: 1.31
tags: [kubernetes, operations, backup, upgrade]
status: draft
---

# Backup and upgrade

## 1. Summary

A cluster needs two kinds of backup: the `etcd` snapshot for cluster state and the storage backup for application data. An upgrade moves one minor version at a time. The control plane goes first, then the nodes.

## 2. Why it matters

`etcd` holds every object. A failed upgrade or a bad delete can remove objects that a manifest does not describe. Version skew rules decide which order is safe. A tested backup is the only fast way back.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Snapshot** | A point-in-time copy of `etcd`. |
| **Version skew** | The allowed version difference between components. |
| **Drain** | The removal of pods from a node. |
| **Cordon** | The mark that stops new pods on a node. |
| **`kubeadm upgrade`** | The supported upgrade path for `kubeadm` clusters. |
| **Deprecated API** | An API that a later version removes. |
| **Rollback** | The return to the previous version or state. |

## 4. How it works

`etcdctl snapshot save` writes the database to a file. `snapshot restore` writes a new data directory. You then point one member at the new directory.

Storage backups use volume snapshots or a database dump. A snapshot is not a backup until you restore it in a test.

The version skew policy allows the kubelet to be up to three minor versions behind the API server. `kubectl` may be one minor version off. The control plane is never newer than the API server.

The `kubeadm` order is: upgrade the control plane package, run `kubeadm upgrade apply`, then upgrade each node and run `kubeadm upgrade node`.

> **WARNING:** Do not skip a minor version in an upgrade. Go from 1.30 to 1.31, then to 1.32.

> **NOTE:** Managed clusters run the control plane upgrade for you. You upgrade the node pools and drain nodes yourself.

## 5. Diagrams

```mermaid
flowchart TD
  B[Backup] --> E[etcd snapshot]
  B --> V[Volume snapshot]
  E --> R[Restore test]
  V --> R
  R --> UP[Upgrade plan]
  UP --> CP[Control plane]
  CP --> NODES[Nodes]
```

The diagram shows that a tested restore comes before an upgrade.

```mermaid
sequenceDiagram
  participant O as Operator
  participant N as Node
  participant A as API server
  O->>A: Cordon node
  O->>N: Drain pods
  N->>A: Pods move
  O->>N: Upgrade kubelet
  O->>A: Uncordon node
```

The sequence shows one node upgrade step.

## 6. Example

An `etcd` backup job:

```yaml
apiVersion: batch/v1
kind: CronJob
metadata:
  name: etcd-backup
  namespace: kube-system
spec:
  schedule: "0 3 * * *"            # Every day at 03:00
  jobTemplate:
    spec:
      template:
        spec:
          hostNetwork: true        # Reach the local etcd
          nodeName: cp-1           # Run on a control plane node
          tolerations:
            - operator: Exists     # Control plane taint
          restartPolicy: OnFailure
          containers:
            - name: backup
              image: registry.k8s.io/etcd:3.5.15-0
              command:
                - sh
                - -c
                - >
                  etcdctl --endpoints=https://127.0.0.1:2379
                  --cacert=/etc/kubernetes/pki/etcd/ca.crt
                  --cert=/etc/kubernetes/pki/etcd/server.crt
                  --key=/etc/kubernetes/pki/etcd/server.key
                  snapshot save /backup/snap-$(date +%F).db
              volumeMounts:
                - name: backup
                  mountPath: /backup
                - name: etcd-certs
                  mountPath: /etc/kubernetes/pki/etcd
                  readOnly: true
          volumes:
            - name: backup
              persistentVolumeClaim:
                claimName: etcd-backup
            - name: etcd-certs
              hostPath:
                path: /etc/kubernetes/pki/etcd
```

## 7. Procedure

1. Do this: take an `etcd` snapshot (read-only).
   ```bash
   kubectl exec -n kube-system etcd-cp -- \
     etcdctl --cacert /etc/kubernetes/pki/etcd/ca.crt \
     --cert /etc/kubernetes/pki/etcd/server.crt \
     --key /etc/kubernetes/pki/etcd/server.key \
     snapshot save /var/lib/etcd/snap.db
   ```
   Expected output: `Snapshot saved at /var/lib/etcd/snap.db`.
2. Do this: check the snapshot status.
   ```bash
   kubectl exec -n kube-system etcd-cp -- \
     etcdctl snapshot status /var/lib/etcd/snap.db -w table
   ```
3. Do this: copy the file off the node.
   ```bash
   kubectl cp kube-system/etcd-cp:/var/lib/etcd/snap.db ./snap.db
   ```
4. Do this: check the versions before an upgrade.
   ```bash
   kubectl version
   kubectl get nodes
   ```
5. Do this: find removed APIs.
   ```bash
   kubectl get --raw /metrics | grep apiserver_requested_deprecated_apis
   ```
6. Do this: upgrade one node in a test cluster (changes the cluster).
   ```bash
   kubectl drain worker-1 --ignore-daemonsets --delete-emptydir-data
   kubectl uncordon worker-1
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Snapshot file is empty | Wrong endpoint or certificates | Check the flags and the etcd pod. |
| Restore fails | Data directory is not empty | Use a new empty directory. |
| Upgrade blocks on an API | A removed API is still in use | Migrate the manifest first. |
| Drain is blocked | A pod has no controller or a PDB | Delete the pod or raise the budget. |
| Nodes lag the control plane | Skew limit is exceeded | Upgrade the kubelets. |

## 9. Best practices

1. Snapshot `etcd` on a schedule and keep the files off the cluster.
2. Test a restore at least once each quarter.
3. Read the version skew policy before each upgrade.
4. Check removed APIs with a tool before the upgrade.
5. Upgrade one node at a time and watch the health.

## 10. Related topics

- [`etcd`](../01-architecture/03-etcd.md)
- [Node maintenance](05-node-maintenance.md)
- [Volume snapshots](../05-storage/04-snapshots.md)
- [Managed Kubernetes and local tools](../09-ecosystem/05-managed-kubernetes-and-local-tools.md)

## 11. Check yourself

1. Which two backups does a cluster need?
2. Which component upgrades first?
3. Can you skip a minor version?
4. What does `drain` do?
5. How far behind may a kubelet be from the API server?

<details>
<summary>Answers</summary>

1. An `etcd` snapshot and a storage backup.
2. The control plane.
3. No.
4. It cordons the node and evicts its pods.
5. Up to three minor versions.

</details>

## 12. Quick reference

```bash
etcdctl snapshot save snap.db              # Backup
etcdctl snapshot status snap.db -w table   # Verify
etcdctl snapshot restore snap.db --data-dir=/var/lib/etcd-new
kubectl version                            # Client and server
kubectl get nodes                          # Node versions
kubectl drain node --ignore-daemonsets --delete-emptydir-data
kubectl uncordon node                      # Allow pods again
```
