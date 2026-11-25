=== Portable Network Graphics (*.png)|*.png|| @ FUN_14002c150 14002c150

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14002c150(longlong param_1)

{
  int *piVar1;
  int iVar2;
  undefined8 uVar3;
  char cVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  longlong lVar8;
  undefined4 uVar9;
  undefined1 auStack_658 [32];
  undefined4 local_638;
  wchar_t *local_630;
  longlong local_628;
  undefined4 local_620;
  undefined4 local_618;
  longlong local_608 [5];
  longlong *local_5e0;
  undefined1 local_5d0 [40];
  undefined1 local_5a8 [1424];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_658;
  FUN_1402d2e00(local_5a8,0,0x590);
  local_618 = 1;
  local_620 = 0;
  local_630 = L"Portable Network Graphics (*.png)|*.png||";
  local_638 = 0x200006;
  local_628 = param_1;
  FUN_1401298e8(local_5a8,0,&DAT_14034796c,&DAT_14034796c);
  lVar5 = FUN_14012a628(local_5a8);
  if (lVar5 == 1) {
    lVar5 = *(longlong *)(param_1 + 0x770);
    plVar6 = (longlong *)FUN_14012a808(local_5a8,local_608);
    lVar8 = -1;
    do {
      lVar8 = lVar8 + 1;
    } while (*(short *)(*plVar6 + lVar8 * 2) != 0);
    local_608[1] = 0;
    local_608[2] = 0;
    local_608[3] = 0;
    local_608[4] = 0;
    FUN_140003b50(local_608 + 1);
    local_5e0 = local_608 + 1;
    uVar3 = *(undefined8 *)(lVar5 + 8);
    FUN_1400034a0(local_5d0,local_608 + 1);
    cVar4 = FUN_140055a30(uVar3,local_5d0);
    uVar9 = FUN_140002a40(local_608 + 1);
    LOCK();
    piVar1 = (int *)(local_608[0] + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      uVar9 = (**(code **)(**(longlong **)(local_608[0] + -0x18) + 8))();
    }
    if (cVar4 == '\0') {
      puVar7 = (undefined8 *)FUN_1400c0ae0(uVar9,local_608,0x160);
      FUN_140100198(*puVar7,0x80000010,0);
    }
    else {
      puVar7 = (undefined8 *)FUN_1400c0ae0(uVar9,local_608,0x180);
      FUN_140100198(*puVar7,0x40,0);
    }
    LOCK();
    piVar1 = (int *)(local_608[0] + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_608[0] + -0x18) + 8))();
    }
  }
  FUN_140129d00(local_5a8);
  return;
}


=== image/png @ FUN_140055a30 140055a30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_140055a30(longlong param_1,undefined8 param_2)

{
  undefined4 *puVar1;
  longlong lVar2;
  undefined1 auVar3 [16];
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  ulonglong uVar8;
  undefined8 *****pppppuVar9;
  uint uVar10;
  undefined1 auStack_88 [32];
  undefined8 *****local_68 [3];
  ulonglong local_50;
  uint local_48 [2];
  undefined8 local_40;
  uint local_38 [2];
  undefined4 local_30;
  undefined4 uStack_2c;
  undefined4 uStack_28;
  undefined4 uStack_24;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  local_40 = param_2;
  if (*(longlong *)(param_1 + 0x38) != 0) {
    local_38[0] = 0;
    local_48[0] = 0;
    GdipGetImageEncodersSize(local_38,local_48);
    if (local_48[0] != 0) {
      auVar3._8_8_ = 0;
      auVar3._0_8_ = (ulonglong)local_48[0] / 0x68 + 1;
      uVar5 = SUB168(ZEXT816(0x68) * auVar3,0);
      if (SUB168(ZEXT816(0x68) * auVar3,8) != 0) {
        uVar5 = 0xffffffffffffffff;
      }
      lVar6 = thunk_FUN_1400f3188(uVar5);
      if (lVar6 == 0) {
        lVar6 = 0;
      }
      else {
        FUN_1402d2e00(lVar6,0,uVar5);
      }
      GdipGetImageEncoders(local_38[0],local_48[0]);
      uVar8 = 0;
      if (local_38[0] != 0) {
        do {
          lVar2 = *(longlong *)(uVar8 * 0x68 + 0x40 + lVar6);
          lVar7 = 0;
          while ((*(wchar_t *)(lVar2 + lVar7 * 2) == L"image/png"[lVar7] &&
                 (*(wchar_t *)(lVar2 + 2 + lVar7 * 2) == L"image/png"[lVar7 + 1]))) {
            lVar7 = lVar7 + 2;
            if (lVar7 == 10) {
              puVar1 = (undefined4 *)(uVar8 * 0x68 + lVar6);
              local_30 = *puVar1;
              uStack_2c = puVar1[1];
              uStack_28 = puVar1[2];
              uStack_24 = puVar1[3];
              if (lVar6 != 0) {
                FUN_140004c40(lVar6);
              }
              lVar6 = *(longlong *)(param_1 + 0x38);
              FUN_1400034a0(local_68,param_2);
              pppppuVar9 = local_68;
              if (7 < local_50) {
                pppppuVar9 = local_68[0];
              }
              iVar4 = GdipSaveImageToFile(*(undefined8 *)(lVar6 + 8),pppppuVar9,&local_30,0);
              if (iVar4 == 0) {
                iVar4 = 0;
              }
              else {
                *(int *)(lVar6 + 0x10) = iVar4;
              }
              FUN_140002a40(local_68);
              FUN_140002a40(param_2);
              return (ulonglong)(iVar4 == 0);
            }
          }
          uVar10 = (int)uVar8 + 1;
          uVar8 = (ulonglong)uVar10;
        } while (uVar10 < local_38[0]);
      }
      if (lVar6 != 0) {
        FUN_140004c40(lVar6);
      }
    }
  }
  uVar8 = FUN_140002a40(param_2);
  return uVar8 & 0xffffffffffffff00;
}


