//@ only-i8085
//@ compile-flags: --crate-type=lib -C no-prepopulate-passes
#![no_std]

#[repr(C)]
pub struct Bytes3 { pub bytes: [u8; 3] }
#[repr(C)]
pub struct Words6 { pub words: [u16; 3] }

// CHECK-LABEL: define {{.*}} @accept3(
// CHECK-SAME: ptr {{.*}} byval({{.*}}) align 1 {{.*}}, i16
#[no_mangle]
pub extern "C" fn accept3(a: Bytes3, tail: u16) -> u16 {
    u16::from(a.bytes[0]) + u16::from(a.bytes[2]) + tail
}

// CHECK-LABEL: define {{.*}} @accept6(
// CHECK-SAME: ptr {{.*}} byval({{.*}}) align 1 {{.*}}, i8
#[no_mangle]
pub extern "C" fn accept6(a: Words6, tail: u8) -> u16 {
    a.words[0] ^ a.words[2] ^ u16::from(tail)
}

unsafe extern "C" { fn c_accept(a: Words6, tail: u8) -> u16; }
// CHECK-LABEL: define {{.*}} @send6(
// CHECK: call {{.*}} @c_accept(ptr {{.*}} byval({{.*}}) align 1 {{.*}}, i8
#[no_mangle]
pub unsafe extern "C" fn send6() -> u16 {
    unsafe { c_accept(Words6 { words: [0x1234, 0xabcd, 0x5678] }, 0x9a) }
}
