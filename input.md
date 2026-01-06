# Elementa Wallet

A secure, decentralized wallet for the Elementa Protocol, featuring Proof-of-Work mining simulation, mineral minting, and staking.

## Features

- **Secure Vault**: PIN-protected encrypted key storage using Argon2 and ChaCha20Poly1305
- **Multi-Asset Support**: ERC-20 (EATH) and ERC-1155 (Minerals) tokens
- **Staking & Decay**: Uranium staking with inactivity penalties
- **Transaction Signing**: Legacy and EIP-1559 transaction support
- **Biometric Authentication**: WebAuthn integration for enhanced security
- **Audit Logging**: Tamper-proof activity logs

## Project Structure

- `frontend/`: React/TypeScript app with Vite, Zustand state management
- `backend/`: Hardhat project with Solidity contracts
- `core-rust/`: Rust cryptographic library for key management and signing
- `wasm/`: WebAssembly bindings for browser integration
- `docs/`: Documentation and guides

## Setup

### Prerequisites

- Node.js 18+ (LTS recommended)
- Rust 1.70+
- Hardhat (installed via npm)

### Installation

1. Clone the repo
2. Install dependencies:
   ```bash
   cd backend && npm install
   cd ../frontend && npm install
   cd ../core-rust && cargo build
   cd ../wasm && wasm-pack build --target web
   ```

3. Deploy contracts:
   ```bash
   cd backend
   npx hardhat node  # Start local network
   npx hardhat run scripts/deploy_protocol.js --network localhost
   ```

4. Start frontend:
   ```bash
   cd frontend
   npm run dev
   ```

## Testing

- Unit tests: `cd backend && npx hardhat test`
- E2E tests: `cd frontend && npm run test:e2e`
- Rust tests: `cd core-rust && cargo test`

## Security

- Keys are encrypted with PIN-derived keys
- All sensitive data uses zeroize for memory wiping
- Contracts follow OpenZeppelin best practices

## License

MIT