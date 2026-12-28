import Darwin

enum ResourceUsage {
    static func current() -> [String: JSONValue] {
        var usage = rusage()
        guard getrusage(RUSAGE_SELF, &usage) == 0 else { return [:] }
        return [
            "cpu_user_us": .int(microseconds(usage.ru_utime)),
            "cpu_system_us": .int(microseconds(usage.ru_stime)),
            "max_rss_bytes": .number(usage.ru_maxrss),
            "page_faults": .number(usage.ru_majflt),
            "voluntary_switches": .number(usage.ru_nvcsw),
            "involuntary_switches": .number(usage.ru_nivcsw),
        ]
    }

    private static func microseconds(_ time: timeval) -> Int64 {
        Int64(time.tv_sec) * 1_000_000 + Int64(time.tv_usec)
    }
}
