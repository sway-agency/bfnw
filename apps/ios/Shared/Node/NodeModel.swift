import Foundation
import Observation
import UIKit

@MainActor
@Observable
final class NodeModel {
    static let shared = NodeModel()
    private static let syncInterval: Duration = .seconds(5)
    private static let flushInterval: Duration = .seconds(30)

    let journal = RunJournal()
    var settings = NodeSettings.load()
    private(set) var hasJoined = NodeSettings.load().isComplete
    private(set) var engine: NodeEngine?
    private(set) var activity: WalletActivity?
    private(set) var status = NodeStatus()
    private(set) var isReady = false
    private(set) var startFailed = false
    private var loop: Task<Void, Never>?
    private var nextNonce: UInt64 = 0
    private var lastFlush = ContinuousClock.now

    func start() async {
        guard engine == nil else { return }
        NetworkMonitor.shared.start()
        SystemObservers.start()
        Telemetry.record("app_launch", DeviceContext.fixed())
        do {
            let engine = NodeEngine(identity: try NodeIdentity.load())
            let activity = WalletActivity(account: engine.identity.account)
            engine.onApplied = { [weak self] block in self?.activity?.ingest(block) }
            engine.onReset = { [weak self] in self?.resetActivity() }
            engine.mayAttest = { [weak self] in self?.mayAttest() ?? false }
            self.engine = engine
            self.activity = activity
            await engine.restore()
            refreshStatus()
            isReady = true
        } catch {
            Telemetry.error("identity", error)
            startFailed = true
        }
    }

    func join(name: String, participates: Bool) {
        settings.deviceName = name.trimmingCharacters(in: .whitespacesAndNewlines)
        settings.participates = participates
        saveSettings()
    }

    func saveSettings() {
        settings.save()
        hasJoined = settings.isComplete
        Telemetry.record("settings_saved", [
            "server": .string(settings.serverURL),
            "participates": .bool(settings.participates),
        ])
        resume()
    }

    func resume() {
        loop?.cancel()
        guard settings.isComplete, UIApplication.shared.applicationState == .active else { return }
        loop = Task { [weak self] in
            while !Task.isCancelled {
                let uncancellable = Task { await self?.tick(trigger: "foreground") }
                await uncancellable.value
                try? await Task.sleep(for: Self.syncInterval)
            }
        }
    }

    func pause() {
        loop?.cancel()
        loop = nil
    }

    func tick(trigger: String) async {
        guard let engine, settings.isComplete else { return }
        let report = await engine.sync(trigger: trigger, settings: settings)
        status.record(report, engine: engine)
        if trigger != "foreground" || ContinuousClock.now - lastFlush > Self.flushInterval {
            await flush()
        }
    }

    func flush() async {
        guard let engine, let client = try? engine.client(settings) else { return }
        lastFlush = .now
        await TelemetryUploader.flush(client, deviceId: engine.identity.deviceId)
        status.pendingTelemetryBytes = Telemetry.store.pendingBytes
    }

    func name(of account: Data?) -> String? {
        ContactStore.name(of: account)
    }

    func send(_ units: UInt64, to peer: Recipient) async throws -> TransactionResponse {
        guard let engine else { throw CoreError.InvalidAccount }
        let recipient = peer.account
        let nonce = max(nextNonce, (try? engine.replica.nextNonce(account: engine.identity.account)) ?? 0)
        let response = try await engine.transfer(to: peer, units: units, nonce: nonce, settings: settings)
        if response.status == "pending" {
            nextNonce = nonce + 1
            activity?.addPending(hash: response.hash, recipient: recipient, units: units)
        }
        return response
    }

    func runBenchmark(_ trigger: BenchmarkRun.Trigger = .foreground) async {
        do {
            let run = try await Benchmark.run(trigger: trigger)
            journal.record(run)
            Telemetry.record("benchmark", run.telemetry)
        } catch {
            Telemetry.error("benchmark", error)
        }
    }

    private func mayAttest() -> Bool {
        guard settings.participates else { return false }
        if UIApplication.shared.applicationState == .active { return true }
        return BatteryReading.current().isCharging && NetworkMonitor.shared.isOnWiFi
    }

    private func resetActivity() {
        guard let engine else { return }
        activity = WalletActivity(account: engine.identity.account)
        nextNonce = 0
    }

    private func refreshStatus() {
        guard let engine else { return }
        status.localHeight = engine.localHeight
        status.balance = engine.balance()
        status.pendingTelemetryBytes = Telemetry.store.pendingBytes
    }
}
