using BioNetEngine: sm64_at, mix64, fnv1a64, stream_key, bn_exp, round_ties_away, bn_clamp, u53, uniform_index, ExpDomainError

@testset "splitmix64" begin
    @test [sm64_at(UInt64(0), UInt64(i)) for i in 0:3] == UInt64[0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F, 0xF88BB8A8724C81EC]
    @test [sm64_at(UInt64(1234567), UInt64(i)) for i in 0:3] == UInt64[0x599ED017FB08FC85, 0x2C73F08458540FA5, 0x883EBCE5A3F27C77, 0x3FBEF740E9177B3F]
    @test mix64(UInt64(0)) == 0
    @test mix64(UInt64(1)) == 0x5692161D100B05E5
end

@testset "fnv and streams" begin
    f(s) = fnv1a64(codeunits(s))
    @test f("") == 0xCBF29CE484222325
    @test f("a") == 0xAF63DC4C8601EC8C
    @test f("pop:in") == 0x9453A4C0A99711A1
    @test f("pop:exc") == 0xC4EF896040405068
    @test f("proj:ee") == 0x45E2213CBC51EE02
    @test f("proj:in_exc") == 0xEE57B133B941C87E
    @test stream_key(UInt64(42), "pop:in") == 0x63A7AC071DF502E1
    k = stream_key(UInt64(12345), "pop:in")
    @test k == 0x9396D42511C0F4E5
    @test [sm64_at(k, UInt64(i)) for i in 0:2] == UInt64[0x743CDE915B4B7129, 0xC11F3BE2100E3F08, 0xB315A75B0303CD76]
end

@testset "bn_exp" begin
    vec = [(0.0, 0x3FF0000000000000), (-0.005, 0x3FEFD7246927D28B), (-0.02, 0x3FEF5DC99BADEC5B),
        (-0.1 / 3.0, 0x3FEEF36F2DF78404), (-1.0, 0x3FD78B56362CEF38), (1.0, 0x4005BF0A8B14576A),
        (-10.0, 0x3F07CD79B5647C9A), (0.5, 0x3FFA61298E1E069C), (-700.0, 0x00D14F2B0FB9307F),
        (700.0, 0x7F0D945DF4F8EC8E), (-1e-300, 0x3FF0000000000000)]
    for (x, b) in vec
        @test reinterpret(UInt64, bn_exp(x)) == b
    end
    @test_throws ExpDomainError bn_exp(701.0)
    @test_throws ExpDomainError bn_exp(NaN)
    worst = 0
    for x in range(-50.0, 5.0; length = 10000)
        d = abs(Int64(reinterpret(UInt64, bn_exp(x))) - Int64(reinterpret(UInt64, exp(x))))
        worst = max(worst, d)
    end
    @test worst <= 1
end

@testset "rounding and clamp" begin
    for (x, r) in [(0.0, 0), (0.49999999999999994, 0), (0.5, 1), (1.5, 2), (2.5, 3), (-0.5, -1), (-2.5, -3),
                   (19.999999999999996, 20), (3.4999, 3)]
        @test round_ties_away(x) == r
    end
    @test bn_clamp(1.0, 0.0, 0.5) == 0.5
    @test bn_clamp(-1.0, 0.0, 0.5) == 0.0
    @test bn_clamp(0.25, 0.0, 0.5) == 0.25
end

@testset "u53 and uniform_index" begin
    @test u53(UInt64(0)) == 0.0
    @test reinterpret(UInt64, u53(typemax(UInt64))) == 0x3FEFFFFFFFFFFFFF
    @test uniform_index(typemax(UInt64), 10) == 9
    @test uniform_index(0, 10) == 0
    @test uniform_index(UInt64(1) << 63, 10) == 5
end
