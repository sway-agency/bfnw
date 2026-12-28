import Foundation

extension NodeEngine {
    func attest(_ block: AppliedBlock, client: NetworkClient) async -> Bool {
        do {
            let message = try attestationBytes(height: block.height, blockHash: block.hash, rewardTo: identity.account)
            let key = identity.validator
            let clock = ContinuousClock()
            let start = clock.now
            let signature = try await Task.detached(priority: .userInitiated) { try key.sign(message) }.value
            let signUs = Clock.microseconds(clock.now - start)
            Telemetry.record("attestation_signed", [
                "height": .number(block.height),
                "sign_us": .number(signUs),
                "signature_bytes": .number(signature.count),
                "hardware": .bool(key.isHardwareBacked),
            ])
            let request = AttestationRequest(deviceId: identity.deviceId, height: block.height, signature: signature.base64EncodedString())
            let (response, stats): (AttestationResponse, RequestStats) = try await client.post("/v0/attestations", request)
            var data = stats.telemetry
            data["height"] = .number(block.height)
            data["outcome"] = .string(response.outcome)
            data["block_finalized"] = .bool(response.blockFinalized)
            data["finalized_now"] = .bool(response.finalizedNow)
            data["finality_latency_ms"] = response.latencyMs.map(JSONValue.int) ?? .null
            data["server_verify_us"] = .int(response.verifyUs)
            Telemetry.record("attestation_sent", data)
            return response.outcome == "counted"
        } catch {
            Telemetry.error("attestation_\(block.height)", error)
            return false
        }
    }
}
