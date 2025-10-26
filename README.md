# Unruggable Vault Program (Mainnet Verifiable Build)

This repository contains the **verifiable source code** for the deployed **Solana program** `unruggable_vault`,  
built using [Anchor](https://book.anchor-lang.com/) with deterministic and reproducible compilation enabled.

---

## 📦 Program Details

| Property | Value |
|-----------|--------|
| **Program Name** | `unruggable_vault` |
| **Program ID** | `65wPx8u3RL9B4pM3MEbR7dxXXq8wqrvUNHmmPv2QR8Aj` |
| **Cluster** | `mainnet-beta` |
| **Upgrade Authority** | `7Ys1J7RoZnKxeq8dQqg4RMFmdgbL6CgPYpAe7sMZRmkJ` |
| **Language** | Rust |
| **Framework** | Anchor v0.31+ |
| **Verification Type** | `--verifiable` build |

---

## 🏗 Build and Deployment

This program was compiled using **Anchor's verifiable build system** to guarantee byte-for-byte reproducibility.

### Build Locally
```bash
anchor build --verifiable
