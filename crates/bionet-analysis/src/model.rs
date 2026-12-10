//! A component as an autonomous-or-not ODE system x' = f(t, x), with symbolic Jacobian and RK4.
use crate::expr::{diff, eval, EvalError, Scope};
use bionet_core::ir::{ComponentIr, Expr};
use bionet_core::ports::{PortDir, PortType};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum ModelError {
    UnknownParam(String),
    UnknownInput(String),
    UnknownState(String),
    Eval(EvalError),
    NotTwoStates(String),
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelError::UnknownParam(n) => write!(f, "unknown parameter `{n}`"),
            ModelError::UnknownInput(n) => write!(f, "unknown input port `{n}`"),
            ModelError::UnknownState(n) => write!(f, "unknown state `{n}`"),
            ModelError::Eval(e) => write!(f, "{e}"),
            ModelError::NotTwoStates(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for ModelError {}

impl From<EvalError> for ModelError {
    fn from(e: EvalError) -> Self {
        ModelError::Eval(e)
    }
}

/// Parameter values (defaults, overridable), continuous input values (0 by default), the reserved
/// variables `dt` (default 0.1 ms), `idx` (0) and `pop_size` (1), and the ODE right-hand sides.
#[derive(Clone, Debug)]
pub struct OdeModel {
    pub id: String,
    params: BTreeMap<String, f64>,
    inputs: BTreeMap<String, f64>,
    reserved: BTreeMap<String, f64>,
    states: Vec<String>,
    inits: Vec<Expr>,
    rhs: Vec<Expr>,
    /// jac[i][j] = d rhs_i / d state_j
    jac: Vec<Vec<Expr>>,
}

struct Ctx<'a> {
    m: &'a OdeModel,
    t: f64,
    x: &'a [f64],
}

impl Scope for Ctx<'_> {
    fn get(&self, name: &str) -> Option<f64> {
        if name == "t" {
            return Some(self.t);
        }
        if let Some(i) = self.m.states.iter().position(|s| s == name) {
            return self.x.get(i).copied();
        }
        self.m.params.get(name).or_else(|| self.m.inputs.get(name)).or_else(|| self.m.reserved.get(name)).copied()
    }
}

impl OdeModel {
    pub fn new(ir: &ComponentIr) -> OdeModel {
        let states: Vec<String> = ir.states.iter().map(|s| s.name.clone()).collect();
        let rhs: Vec<Expr> = states
            .iter()
            .map(|s| ir.odes.iter().find(|o| &o.state == s).map(|o| o.rhs.clone()).unwrap_or(Expr::Num(0.0)))
            .collect();
        let jac = rhs.iter().map(|f| states.iter().map(|s| diff(f, s)).collect()).collect();
        let inputs = ir
            .ports
            .iter()
            .filter(|p| p.dir == PortDir::In && p.ty != PortType::Spikes)
            .map(|p| (p.name.clone(), 0.0))
            .collect();
        let reserved = [("dt", 0.1), ("idx", 0.0), ("pop_size", 1.0)].iter().map(|(k, v)| (k.to_string(), *v)).collect();
        OdeModel {
            id: ir.id.clone(),
            params: ir.params.iter().map(|p| (p.name.clone(), p.default)).collect(),
            inputs,
            reserved,
            states,
            inits: ir.states.iter().map(|s| s.init.clone()).collect(),
            rhs,
            jac,
        }
    }

    pub fn set_param(&mut self, name: &str, v: f64) -> Result<(), ModelError> {
        match self.params.get_mut(name) {
            Some(slot) => {
                *slot = v;
                Ok(())
            }
            None => Err(ModelError::UnknownParam(name.to_string())),
        }
    }

    pub fn param(&self, name: &str) -> Option<f64> {
        self.params.get(name).copied()
    }

    pub fn set_input(&mut self, port: &str, v: f64) -> Result<(), ModelError> {
        match self.inputs.get_mut(port) {
            Some(slot) => {
                *slot = v;
                Ok(())
            }
            None => Err(ModelError::UnknownInput(port.to_string())),
        }
    }

    /// Value of the reserved variable `dt` used when an expression reads it.
    pub fn set_dt(&mut self, dt: f64) {
        self.reserved.insert("dt".into(), dt);
    }

    pub fn states(&self) -> &[String] {
        &self.states
    }

    pub fn state_index(&self, name: &str) -> Option<usize> {
        self.states.iter().position(|s| s == name)
    }

    /// Initial state from `StateDecl.init`, evaluated in declaration order (an init may read
    /// parameters and earlier states).
    pub fn initial_state(&self) -> Result<Vec<f64>, EvalError> {
        let mut x = vec![0.0; self.states.len()];
        for (i, e) in self.inits.iter().enumerate() {
            x[i] = eval(e, &Ctx { m: self, t: 0.0, x: &x })?;
        }
        Ok(x)
    }

    pub fn rhs(&self, t: f64, x: &[f64]) -> Result<Vec<f64>, EvalError> {
        let c = Ctx { m: self, t, x };
        self.rhs.iter().map(|e| eval(e, &c)).collect()
    }

    pub fn rhs_expr(&self, state: &str) -> Option<&Expr> {
        self.state_index(state).map(|i| &self.rhs[i])
    }

    /// Evaluate any expression in the model's scope at (t, x).
    pub fn eval_at(&self, e: &Expr, t: f64, x: &[f64]) -> Result<f64, EvalError> {
        eval(e, &Ctx { m: self, t, x })
    }

    /// Symbolic Jacobian d f_i / d x_j at (t, x).
    pub fn jacobian(&self, t: f64, x: &[f64]) -> Result<Vec<Vec<f64>>, EvalError> {
        let c = Ctx { m: self, t, x };
        self.jac.iter().map(|row| row.iter().map(|e| eval(e, &c)).collect()).collect()
    }

    pub(crate) fn jac_entry(&self, i: usize, j: usize, t: f64, x: &[f64]) -> Result<f64, EvalError> {
        eval(&self.jac[i][j], &Ctx { m: self, t, x })
    }
}

/// Sampled solution: `x[k]` is the state vector at `t[k]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trajectory {
    pub t: Vec<f64>,
    pub x: Vec<Vec<f64>>,
}

impl Trajectory {
    /// Column of one state.
    pub fn column(&self, i: usize) -> Vec<f64> {
        self.x.iter().map(|r| r[i]).collect()
    }
}

/// One classical RK4 step.
pub fn rk4_step(m: &OdeModel, t: f64, x: &[f64], dt: f64) -> Result<Vec<f64>, EvalError> {
    let axpy = |a: &[f64], k: &[f64], h: f64| -> Vec<f64> { a.iter().zip(k).map(|(a, k)| a + h * k).collect() };
    let k1 = m.rhs(t, x)?;
    let k2 = m.rhs(t + 0.5 * dt, &axpy(x, &k1, 0.5 * dt))?;
    let k3 = m.rhs(t + 0.5 * dt, &axpy(x, &k2, 0.5 * dt))?;
    let k4 = m.rhs(t + dt, &axpy(x, &k3, dt))?;
    Ok((0..x.len()).map(|i| x[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])).collect())
}

/// Integrate `steps` RK4 steps from (t0, x0), recording the start and every `every`-th step.
/// Event rules (resets) are ignored: this is for smooth systems (chapter 7).
pub fn rk4(m: &OdeModel, x0: &[f64], t0: f64, dt: f64, steps: usize, every: usize) -> Result<Trajectory, EvalError> {
    let every = every.max(1);
    let mut tr = Trajectory { t: vec![t0], x: vec![x0.to_vec()] };
    let mut x = x0.to_vec();
    for k in 1..=steps {
        x = rk4_step(m, t0 + (k - 1) as f64 * dt, &x, dt)?;
        if k % every == 0 {
            tr.t.push(t0 + k as f64 * dt);
            tr.x.push(x.clone());
        }
    }
    Ok(tr)
}
