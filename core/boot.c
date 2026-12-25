typedef unsigned int x8a7_u32;

/*
 * This is the first native X8A7-side boot component.
 * It is compiled to WebAssembly and calls the browser's print_line import.
 */
__attribute__((import_module("env"), import_name("print_line")))
extern void x8a7_host_print_line(const char *message, x8a7_u32 length);

__attribute__((export_name("x8a7_power_on")))
void x8a7_power_on(void) {
    static const char message[] =
        "this wasn't printed with HTML, but X8A7 isn't bootable yet. for now, here's this line";

    x8a7_host_print_line(message, (x8a7_u32)(sizeof(message) - 1));
}
