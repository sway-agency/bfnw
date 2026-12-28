import Foundation

@MainActor
final class NodeEngine {
    private static let pageSize = 200
    private static let maxPages = 50
    private static let attestationWindow: UInt64 = 30

    let identity: NodeIdentity
    let store = BlockStore()
    private(set) var replica = Replica()
    private(set) var isBusy = false
    private var registered = false
    var onApplied: ((AppliedBlock) -> Void)?
    var onReset: (() -> Void)?
    var mayAttest: () -> Bool = { true }

    init(identity: NodeIdentity) {
        self.identity = identity
    }

    var localHeight: UInt64 { (try? replica.nextHeight()) ?? 0 }

    func client(_ settings: NodeSettings) throws -> NetworkClient {
        try NetworkClient(settings: settings, deviceId: identity.deviceId)
    }

    func sync(trigger: String, settings: NodeSettings) async -> SyncReport {
        var report = SyncReport()
        guard !isBusy else {
            Telemetry.record("sync_skipped", ["trigger": .string(trigger)])
            return report
        }
        isBusy = true
        defer { isBusy = false }
        let clock = ContinuousClock()
        let start = clock.now
        Telemetry.record("sync_start", ["trigger": .string(trigger), "local_height": .number(localHeight)])
        do {
            let client = try client(settings)
            try await registerIfNeeded(client, settings: settings)
            try await fetchAll(client, report: &report)
        } catch {
            report.failure = String(describing: error)
            Telemetry.error("sync", error)
        }
        var data = report.telemetry
        data["trigger"] = .string(trigger)
        data["local_height"] = .number(localHeight)
        data["duration_us"] = .number(Clock.microseconds(clock.now - start))
        Telemetry.record("sync_end", data)
        return report
    }

    func registerIfNeeded(_ client: NetworkClient, settings: NodeSettings) async throws {
        guard !registered else { return }
        var metadata = DeviceContext.fixed()
        metadata["wallet_hardware"] = .bool(identity.wallet.isHardwareBacked)
        metadata["validator_hardware"] = .bool(identity.validator.isHardwareBacked)
        metadata["launch_id"] = .string(Telemetry.launchId)
        let request = RegisterRequest(
            walletKey: identity.wallet.publicKey.base64EncodedString(),
            validatorKey: identity.validator.publicKey.base64EncodedString(),
            model: DeviceContext.modelIdentifier(),
            osVersion: ProcessInfo.processInfo.operatingSystemVersionString,
            appVersion: Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "",
            metadata: .object(metadata)
        )
        let (response, stats): (RegisterResponse, RequestStats) = try await client.post("/v0/register", request)
        registered = true
        var data = stats.telemetry
        data["new_device"] = .bool(response.newDevice)
        data["faucet_units"] = .number(response.faucetUnits)
        data["device_id"] = .string(response.deviceId)
        Telemetry.record("register", data)
    }

    private func fetchAll(_ client: NetworkClient, report: inout SyncReport) async throws {
        for _ in 0..<Self.maxPages {
            let query = [
                URLQueryItem(name: "from", value: String(localHeight)),
                URLQueryItem(name: "limit", value: String(Self.pageSize)),
            ]
            let (page, stats): (BlocksResponse, RequestStats) = try await client.get("/v0/blocks", query: query)
            report.serverHeight = page.nextHeight
            var data = stats.telemetry
            data["count"] = .number(page.blocks.count)
            data["server_height"] = .number(page.nextHeight)
            Telemetry.record("blocks_fetched", data)
            if page.nextHeight < localHeight {
                resetChain(reason: "server_behind")
                continue
            }
            for view in page.blocks {
                try await handle(view, client: client, serverHeight: page.nextHeight, report: &report)
            }
            if page.blocks.isEmpty || localHeight >= page.nextHeight { return }
        }
    }

    private func handle(
        _ view: BlockView, client: NetworkClient, serverHeight: UInt64, report: inout SyncReport
    ) async throws {
        guard let bytes = Data(base64Encoded: view.bytes) else { return }
        let applied: AppliedBlock
        do {
            applied = try apply(bytes, view: view)
        } catch CoreError.WrongPrevious, CoreError.UnexpectedHeight {
            resetChain(reason: "fork_at_\(view.height)")
            throw CoreError.WrongPrevious
        }
        report.applied += 1
        guard view.committee.contains(identity.deviceId) else { return }
        guard mayAttest() else {
            report.attestationsDeclined += 1
            return
        }
        guard serverHeight - view.height <= Self.attestationWindow else {
            report.staleSkipped += 1
            return
        }
        report.attestationsSent += 1
        if await attest(applied, client: client) { report.attestationsCounted += 1 }
    }

    private func apply(_ bytes: Data, view: BlockView) throws -> AppliedBlock {
        let clock = ContinuousClock()
        let start = clock.now
        let applied = try replica.applyBlock(bytes: bytes)
        let applyUs = Clock.microseconds(clock.now - start)
        store.append(bytes)
        onApplied?(applied)
        Telemetry.record("block_applied", [
            "height": .number(applied.height),
            "hash": .string(applied.hash.hex),
            "state_root": .string(applied.stateRoot.hex),
            "transactions": .number(applied.transactions),
            "mints": .number(applied.mints),
            "size_bytes": .number(applied.sizeBytes),
            "apply_us": .number(applyUs),
            "block_timestamp_ms": .number(applied.timestampMs),
            "proposed_at_ms": .int(view.proposedAtMs),
            "finalized_at_ms": view.finalizedAtMs.map(JSONValue.int) ?? .null,
            "receive_delay_ms": .int(Clock.nowMs - view.proposedAtMs),
            "committee": .array(view.committee.map(JSONValue.string)),
            "quorum": .number(view.quorum),
            "in_committee": .bool(view.committee.contains(identity.deviceId)),
        ])
        return applied
    }

    func resetChain(reason: String) {
        Telemetry.record("chain_reset", ["reason": .string(reason), "local_height": .number(localHeight)])
        replica = Replica()
        store.reset()
        onReset?()
    }
}
