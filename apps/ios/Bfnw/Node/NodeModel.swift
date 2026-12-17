import Foundation
import Observation

@MainActor
@Observable
final class NodeModel {
    static let shared = NodeModel()
    private static let syncInterval: Duration = .seconds(5)
    private static let flushInterval: Duration = .seconds(30)

    let journal = RunJournal()
    var settings = NodeSettings.load()
    private(set) var engine: NodeEngine?
    private(set) var status = NodeStatus()
    private(set) var peers: [PeerDevice] = []
    private(set) var isWorking = false
    private(set) var notice: LocalizedStringResource?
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
            self.engine = engine
            await engine.restore()
            refreshStatus()
        } catch {
            Telemetry.error("identity", error)
            notice = "error.key"
        }
    }

    func saveSettings() {
        settings.save()
        Telemetry.record("settings_saved", ["server": .string(settings.serverURL), "name": .string(settings.deviceName)])
        resume()
    }

    func resume() {
        loop?.cancel()
        guard settings.isComplete else { return }
        loop = Task { [weak self] in
            while !Task.isCancelled {
                await self?.tick(trigger: "foreground")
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

    func refreshPeers() async {
        guard let engine, let client = try? engine.client(settings) else { return }
        do {
            let (devices, stats): ([PeerDevice], RequestStats) = try await client.get("/v0/devices")
            peers = devices.filter { $0.deviceId != engine.identity.deviceId }
            var data = stats.telemetry
            data["count"] = .number(devices.count)
            Telemetry.record("peers_fetched", data)
        } catch {
            Telemetry.error("peers", error)
        }
    }

    func send(_ units: UInt64, to peer: PeerDevice) async {
        guard let engine else { return }
        isWorking = true
        defer { isWorking = false }
        let nonce = max(nextNonce, (try? engine.replica.nextNonce(account: engine.identity.account)) ?? 0)
        do {
            let response = try await engine.transfer(to: peer, units: units, nonce: nonce, settings: settings)
            if response.status == "pending" {
                nextNonce = nonce + 1
                notice = "transfer.pending"
            } else {
                notice = "transfer.rejected"
            }
        } catch {
            Telemetry.error("transfer", error)
            notice = "transfer.failed"
        }
    }

    func runBenchmark(_ trigger: BenchmarkRun.Trigger = .foreground) async {
        isWorking = true
        defer { isWorking = false }
        do {
            let run = try await Benchmark.run(trigger: trigger)
            journal.record(run)
            Telemetry.record("benchmark", run.telemetry)
        } catch {
            Telemetry.error("benchmark", error)
            notice = "error.benchmark"
        }
    }

    private func refreshStatus() {
        guard let engine else { return }
        status.localHeight = engine.localHeight
        status.balance = engine.balance()
        status.pendingTelemetryBytes = Telemetry.store.pendingBytes
    }
}
