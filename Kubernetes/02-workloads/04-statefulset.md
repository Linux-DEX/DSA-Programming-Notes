---
title: StatefulSet
section: 02-workloads
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, workloads, statefulset, storage]
status: draft
---

# StatefulSet

## 1. Summary

A `StatefulSet` runs pods with a stable name, a stable network identity, and stable storage. It starts pods one at a time, in order. Use it for databases and other clustered software that needs identity.

## 2. Why it matters

Some software cannot use random pod names. A database node needs a fixed name to find its peers and its disk. A `StatefulSet` gives that identity and keeps it across restarts. It also gives ordered start and stop, which many clusters require.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Ordinal** | The index in the pod name, for example `db-0`. |
| **Headless `Service`** | A `Service` with `clusterIP: None` that returns pod IPs. |
| **`volumeClaimTemplates`** | The claim pattern that gives each pod its own volume. |
| **Pod management policy** | `OrderedReady` or `Parallel`. |
| **Governing `Service`** | The headless `Service` named in `serviceName`. |
| **Partition** | A point for a staged rolling update. |

## 4. How it works

A `StatefulSet` names pods `<name>-<ordinal>`, starting at 0. The name does not change after a restart, and the pod keeps its DNS name.

With `OrderedReady`, pod `n` starts only after pod `n-1` is ready. Deletion happens in reverse order. With `Parallel`, all pods start together.

Each pod gets a `PersistentVolumeClaim` from `volumeClaimTemplates`, with a name such as `data-db-0`. The claim stays when the pod is deleted, so the data stays.

The headless `Service` creates a DNS record for each pod: `<pod>.<service>.<namespace>.svc.cluster.local`. Peers use these names to find each other.

> **NOTE:** A `StatefulSet` does not back up your data. Add a backup tool, and test the restore.

## 5. Diagrams

```mermaid
flowchart TD
  SS[StatefulSet db] --> P0[db-0]
  SS --> P1[db-1]
  SS --> P2[db-2]
  P0 --> V0[(data-db-0)]
  P1 --> V1[(data-db-1)]
  P2 --> V2[(data-db-2)]
  SVC[Headless Service] --> P0
```

The diagram shows that each pod has its own claim and its own DNS name.

```mermaid
sequenceDiagram
  participant SS as StatefulSet
  participant P0 as db-0
  participant P1 as db-1
  SS->>P0: Create
  P0-->>SS: Ready
  SS->>P1: Create
  P1-->>SS: Ready
  SS->>SS: Scale complete
```

The sequence shows the ordered start with `OrderedReady`.

## 6. Example

```yaml
apiVersion: v1
kind: Service
metadata:
  name: db-headless
spec:
  clusterIP: None             # Headless: returns pod IPs
  selector:
    app: db
  ports:
    - port: 5432
---
apiVersion: apps/v1
kind: StatefulSet
metadata:
  name: db
spec:
  serviceName: db-headless    # Governing headless Service
  replicas: 3
  podManagementPolicy: OrderedReady
  selector:
    matchLabels:
      app: db
  template:
    metadata:
      labels:
        app: db
    spec:
      containers:
        - name: postgres
          image: postgres:16
          ports:
            - containerPort: 5432
          volumeMounts:
            - name: data
              mountPath: /var/lib/postgresql/data
  volumeClaimTemplates:       # One claim for each pod
    - metadata:
        name: data
      spec:
        accessModes: ["ReadWriteOnce"]
        storageClassName: standard
        resources:
          requests:
            storage: 10Gi
```

## 7. Procedure

1. Do this: apply the service and the set (changes the cluster).
   ```bash
   kubectl apply -f statefulset.yaml
   ```
   Expected output:
   ```
   service/db-headless created
   statefulset.apps/db created
   ```
2. Do this: watch the ordered start.
   ```bash
   kubectl get pods -l app=db -w
   ```
   Expected output: `db-0` becomes `Running` before `db-1` starts.
3. Do this: check the claims.
   ```bash
   kubectl get pvc
   ```
   Expected output:
   ```
   NAME        STATUS   VOLUME    CAPACITY   ACCESS MODES
   data-db-0   Bound    pvc-...   10Gi       RWO
   ```
4. Do this: test the pod DNS name.
   ```bash
   kubectl run dns-test --rm -it --image=busybox:1.36 --restart=Never -- \
     nslookup db-0.db-headless
   ```
5. Do this: scale to 4 (changes the cluster).
   ```bash
   kubectl scale statefulset db --replicas=4
   ```
6. Do this: delete the set; the claims stay (changes the cluster).
   ```bash
   kubectl delete statefulset db
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `db-1` never starts | `db-0` is not ready | Fix the readiness of the earlier pod. |
| Claim stays `Pending` | No `StorageClass` can provision the volume | Check the class and the events. |
| Data is lost after delete | The claim was deleted too | Delete only the pod or set, not the claim. |
| Peer DNS fails | No headless `Service` | Set `serviceName` to a headless `Service`. |
| Rollout is stuck | Pods start in order and one fails | Check the first pod that is not ready. |

## 9. Best practices

1. Use a headless `Service` as the governing service.
2. Use `OrderedReady` unless startup order does not matter.
3. Keep claims when you delete a set.
4. Back up the data with a volume snapshot or a database tool.
5. Test the restore path before you need it.

## 10. Related topics

- [PersistentVolume and PersistentVolumeClaim](../05-storage/02-pv-pvc.md)
- [DNS and CoreDNS](../04-networking/03-dns-coredns.md)
- [Deployments](03-deployments.md)
- [Snapshots](../05-storage/04-snapshots.md)

## 11. Check yourself

1. What three things does a pod keep in a `StatefulSet`?
2. Why does the governing `Service` have no cluster IP?
3. What happens to a claim when a pod is deleted?
4. Which policy starts pods in parallel?
5. How do peers find each pod?

<details>
<summary>Answers</summary>

1. Its name, network identity, and storage.
2. It returns pod IPs, so clients can reach each pod directly.
3. The claim stays, and the new pod mounts it.
4. `Parallel`.
5. By the DNS name that the headless `Service` creates.

</details>

## 12. Quick reference

```bash
kubectl get sts                          # List sets
kubectl get sts db -o wide               # Images and counts
kubectl rollout status sts/db            # Ordered progress
kubectl scale sts db --replicas=5        # Change count
kubectl delete sts db --cascade=orphan   # Keep pods
kubectl get pvc -l app=db                # Claims
```

| Field | Meaning |
|-------|---------|
| `spec.serviceName` | Governing headless `Service` |
| `spec.podManagementPolicy` | `OrderedReady` or `Parallel` |
| `spec.volumeClaimTemplates` | Per-pod storage |
| `spec.updateStrategy.rollingUpdate.partition` | Staged update point |
