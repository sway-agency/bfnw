import Foundation

extension NodeEngine {
    func vote(_ block: AppliedBlock, client: NetworkClient) async -> Bool {
        do {
            let message = try voteBytes(height: block.height, blockHash: block.hash)
            let key = identity.validator
            let clock = ContinuousClock()
            let start = clock.now
            let signature = try await Task.detached(priority: .userInitiated) { try key.sign(message) }.value
            let signUs = Clock.microseconds(clock.now - start)
            Telemetry.record("vote_signed", [
                "height": .number(block.height),
                "sign_us": .number(signUs),
                "signature_bytes": .number(signature.count),
                "hardware": .bool(key.isHardwareBacked),
            ])
            let request = VoteRequest(deviceId: identity.deviceId, height: block.height, signature: signature.base64EncodedString())
            let (response, stats): (VoteResponse, RequestStats) = try await client.post("/v0/votes", request)
            var data = stats.telemetry
            data["height"] = .number(block.height)
            data["outcome"] = .string(response.outcome)
            data["block_finalized"] = .bool(response.blockFinalized)
            data["finalized_now"] = .bool(response.finalizedNow)
            data["finality_latency_ms"] = response.latencyMs.map(JSONValue.int) ?? .null
            data["server_verify_us"] = .int(response.verifyUs)
            Telemetry.record("vote_sent", data)
            return response.outcome == "counted"
        } catch {
            Telemetry.error("vote_\(block.height)", error)
            return false
        }
    }
}
