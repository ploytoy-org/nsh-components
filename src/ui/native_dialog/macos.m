#import <AppKit/AppKit.h>

// NSH 在禁用隐式动画的 CATransaction 内应用命令。NSAlert 会同步播放入场动画，
// 这里待主循环回到普通模式再展示，否则直到事务提交才会显示最后一帧。
void *nsh_alert_schedule(NSView *view, NSString *json, void (^answer)(NSInteger)) {
    __weak NSView *source = view;
    __weak NSWindow *parent = view.window;
    __block NSAlert *alert = nil;
    __block BOOL finished = NO;
    [NSRunLoop.mainRunLoop performBlock:^{
        if (finished) return;
        NSWindow *window = parent;
        if (!window.visible || source.window != window) {
            finished = YES;
            answer(-1);
            return;
        }
        NSDictionary *data = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding]
                                                            options:0 error:nil];
        alert = [NSAlert new];
        alert.alertStyle = NSAlertStyleInformational;
        alert.messageText = data[@"title"];
        alert.informativeText = data[@"description"];
        NSArray *actions = data[@"actions"];
        for (NSDictionary *action in actions) {
            NSButton *button = [alert addButtonWithTitle:action[@"label"]];
            button.keyEquivalent = [action[@"cancel"] boolValue] ? @"\x1b" :
                ([action[@"default"] boolValue] ? @"\r" : @"");
            button.hasDestructiveAction = [action[@"destructive"] boolValue];
        }
        alert.window.appearance = source.effectiveAppearance;
        [alert beginSheetModalForWindow:window completionHandler:^(NSModalResponse response) {
            if (finished) return;
            finished = YES;
            NSInteger index = response - NSAlertFirstButtonReturn;
            answer(index >= 0 && index < (NSInteger)actions.count ? [actions[index][@"index"] integerValue] : -1);
        }];
    }];
    void (^cancel)(void) = ^{
        if (finished) return;
        finished = YES;
        if (alert) [parent endSheet:alert.window returnCode:NSModalResponseCancel];
    };
    return (__bridge_retained void *)[cancel copy];
}

void nsh_alert_release(void *handle) {
    dispatch_async(dispatch_get_main_queue(), ^{
        void (^cancel)(void) = (__bridge_transfer id)handle;
        cancel();
    });
}
