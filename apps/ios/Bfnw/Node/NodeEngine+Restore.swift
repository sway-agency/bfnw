import Foundation

extension NodeEngine {
    func restore() async {
        let blocks = store.loadAll()
        let replica = self.replica
        let clock = ContinuousClock()
        let start = clock.now
        let failedAt = await Task.detached(priority: .userInitiated) {
            blocks.firstIndex { (try? replica.applyBlock(bytes: $0)) == nil }
        }.value
        Telemetry.record("chain_replay", [
            "blocks": .number(blocks.count),
            "file_bytes": .number(store.sizeBytes),
            "duration_us": .number(Clock.microseconds(clock.now - start)),
            "failed_at": failedAt.map(JSONValue.number) ?? .null,
            "local_height": .number(localHeight),
        ])
        if failedAt != nil { resetChain(reason: "replay_failed") }
    }

    func balance() -> UInt64 {
        (try? replica.balance(account: identity.account)) ?? 0
    }

    func transfer(to peer: PeerDevice, units: UInt64, nonce: UInt64, settings: NodeSettings) async throws -> TransactionResponse {
        guard let recipient = Data(base64Encoded: peer.account) else { throw CoreError.InvalidAccount }
        let wallet = identity.wallet
        let message = try transferSigningBytes(senderKey: wallet.publicKey, recipient: recipient, units: units, nonce: nonce)
        let clock = ContinuousClock()
        let start = clock.now
        let signature = try await Task.detached(priority: .userInitiated) { try wallet.sign(message) }.value
        let transaction = try signedTransfer(
            senderKey: wallet.publicKey, recipient: recipient, units: units, nonce: nonce, signature: signature
        )
        Telemetry.record("tx_signed", [
            "units": .number(units),
            "nonce": .number(nonce),
            "recipient": .string(peer.deviceId),
            "sign_with_auth_us": .number(Clock.microseconds(clock.now - start)),
            "transaction_bytes": .number(transaction.count),
        ])
        let request = TransactionRequest(transaction: transaction.base64EncodedString(), deviceId: identity.deviceId)
        let (response, stats): (TransactionResponse, RequestStats) = try await client(settings).post("/v0/transactions", request)
        var data = stats.telemetry
        data["hash"] = .string(response.hash)
        data["status"] = .string(response.status)
        data["reason"] = .optional(response.reason)
        data["server_check_us"] = .int(response.checkUs)
        data["nonce"] = .number(nonce)
        Telemetry.record("tx_submitted", data)
        return response
    }
}
