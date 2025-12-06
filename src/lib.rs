use lotus_extra::math::exponential_approach_two_speed;
use lotus_extra::messages;
use lotus_script::prelude::*;

use lotus_script::rand::gen_f64;
use lotus_script::time::delta;
use lotus_script::var::set_var;

use crate::curves::Curves;

mod curves;

const RPM_MIN: f32 = 400.0;
const RPM_ING_COLD: f32 = 150.0;
const INV_J: f32 = 0.286;
const _M_COLD: f32 = -300.0;
const M_STARTER: f32 = 500.0;

const _SND_STARTER_LOOP_WAITTIME: f32 = 0.3;
const _ND_STARTER_LOOP_STARTTIME: f32 = 0.45;

#[derive(Default)]
pub struct MyScript {
    curves: Curves,

    is_on: bool,
    tank_content: f32,
    general_failure: bool,
    rpm_ign: f32,
    revs_since_start: f32,
    shut_off_finished: bool,
    n_rpm: f32,
    rpm_turbo: f32,

    throttle_valve: f32,
    injection_throttle: f32,
    starter_shut_off: i32,
}

script!(MyScript);

impl Script for MyScript {
    fn init(&mut self) {
        log::info!("--------------------------------------------------");

        self.tank_content = gen_f64() as f32 * (200.0) + 50.0;
        self.rpm_ign = RPM_ING_COLD;

        send_message(
            &messages::std::MomentOfInertia(INV_J),
            [MessageTarget::Parent],
        );
    }

    fn tick(&mut self) {
        let injection_on = self.starter_shut_off >= 0;

        let dying = self.tank_content < 0.0 || self.general_failure;

        // engine starter:

        let min_rpm_start = self.rpm_ign - self.throttle_valve * 5.0;

        if self.n_rpm > min_rpm_start {
            self.revs_since_start += delta() * self.n_rpm / 60.0;
        } else {
            self.revs_since_start = 0.0;
        }

        if !self.shut_off_finished && self.n_rpm < RPM_MIN {
            self.shut_off_finished = true;
        } else if self.n_rpm > RPM_MIN {
            self.shut_off_finished = false;
        }

        if self.is_on && (self.n_rpm < min_rpm_start || !injection_on || dying) {
            self.is_on = false;
            //snd shutdown
        }

        if !self.is_on
            && self.n_rpm > min_rpm_start
            && self.revs_since_start > 0.75
            && injection_on
            && !dying
        {
            self.is_on = true;
            //snd starter_ign
        }

        if self.n_rpm < 100.0 && !injection_on {
            self.n_rpm = 0.0;
        }

        self.turbocharger();

        let m = self.update_rpm(injection_on);

        send_message(&messages::std::Torque(m), [MessageTarget::Parent]);

        self.save_global_vars(m);
    }

    fn on_message(&mut self, msg: lotus_script::message::Message) {
        msg.handle(|rpm: messages::std::RotationSpeed| {
            self.n_rpm = rpm.0;
            Ok(())
        })
        .unwrap();

        msg.handle(|throttle: messages::std::PowerSetting| {
            self.throttle_valve = throttle.0;
            Ok(())
        })
        .unwrap();

        msg.handle(|start_stop: messages::std::EngineStartStop| {
            match start_stop {
                messages::std::EngineStartStop::Start => {
                    if self.starter_shut_off != 1 {
                        set_var("snd_Starter_Init", true);
                    }
                    self.starter_shut_off = 1;
                }
                messages::std::EngineStartStop::Stop => {
                    self.starter_shut_off = -1;
                }
                _ => {
                    self.starter_shut_off = 0;
                }
            }
            Ok(())
        })
        .unwrap();
    }
}

impl MyScript {
    fn update_rpm(&mut self, injection_on: bool) -> f32 {
        if self.throttle_valve > self.injection_throttle {
            self.injection_throttle =
                (self.injection_throttle + delta() * 3.0).min(self.throttle_valve);
        } else {
            self.injection_throttle =
                (self.injection_throttle - delta() * 3.0).max(self.throttle_valve);
        }

        let m = if injection_on && self.is_on {
            (self.injection_throttle
                * self
                    .curves
                    .m_max_throttle
                    .get_value(self.rpm_ign)
                    .expect("get max throttle value")
                + (1.0 - self.injection_throttle)
                    * self
                        .curves
                        .m_min_throttle
                        .get_value(self.rpm_ign)
                        .expect("get min throttle value"))
                * self
                    .curves
                    .m_m_factor_turbo
                    .get_value(self.rpm_turbo)
                    .expect("get turbo factor value")
        } else if self.rpm_ign > 1.0 {
            self.curves
                .m_off
                .get_value(self.rpm_ign)
                .expect("get off value")
        } else {
            0.0
        };

        if self.starter_shut_off > 0 && !self.is_on {
            self.n_rpm += M_STARTER;
        }

        m
    }

    fn turbocharger(&mut self) {
        let target = self
            .curves
            .m_turbofactor_rpm
            .get_value(self.n_rpm)
            .expect("get turbo factor value")
            * self
                .curves
                .m_turbofactor_throttle
                .get_value(self.injection_throttle)
                .expect("get turbo factor throttle value")
            * 100.0;

        self.rpm_turbo = exponential_approach_two_speed(self.rpm_turbo, 2.5, 1.0, target);
    }

    fn save_global_vars(&self, m: f32) {
        set_var("n_rpm", self.n_rpm);
        set_var("m_nm", m);
        set_var("rpm_turbo", self.rpm_turbo);
        set_var("throttle_valve", self.throttle_valve);
        set_var("injection_throttle", self.injection_throttle);
        set_var("starter_shut_off", self.starter_shut_off);
    }
}
