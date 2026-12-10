# Binary64 arithmetic with explicit round-to-nearest PTX instructions (docs/plans/gpu.md D7).
# CUDA.jl compiles with FMA contraction enabled (GPUCompiler ptx.jl: fma_contraction = true), so a plain
# `a * b + c` in a kernel becomes fma.rn.f64 and differs from the CPU in the last bit (planner measured
# 48 513 / 1e6 LIF updates). Inline asm is opaque to LLVM, and ptxas never contracts .rn instructions.
# Every Float64 + - * in kernels.jl uses these. They run only on the device.
@inline dmul(a::Float64, b::Float64) = Base.llvmcall(
    """%3 = call double asm "mul.rn.f64 \$0, \$1, \$2;", "=d,d,d"(double %0, double %1)
    ret double %3""", Float64, Tuple{Float64,Float64}, a, b)
@inline dadd(a::Float64, b::Float64) = Base.llvmcall(
    """%3 = call double asm "add.rn.f64 \$0, \$1, \$2;", "=d,d,d"(double %0, double %1)
    ret double %3""", Float64, Tuple{Float64,Float64}, a, b)
@inline dsub(a::Float64, b::Float64) = Base.llvmcall(
    """%3 = call double asm "sub.rn.f64 \$0, \$1, \$2;", "=d,d,d"(double %0, double %1)
    ret double %3""", Float64, Tuple{Float64,Float64}, a, b)
