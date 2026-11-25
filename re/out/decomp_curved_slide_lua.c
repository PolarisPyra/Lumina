=== FUN_1400a2c80 1400a2c80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a2c80(longlong param_1)

{
  ushort uVar1;
  ulonglong uVar2;
  int iVar3;
  undefined8 uVar4;
  ushort *puVar5;
  undefined8 *puVar6;
  ulonglong uVar7;
  undefined8 ***pppuVar8;
  longlong lVar9;
  bool bVar10;
  undefined1 auStack_c8 [32];
  undefined8 local_a8;
  undefined8 local_a0;
  undefined8 ***local_98;
  undefined8 uStack_90;
  ulonglong local_88;
  ulonglong local_80;
  undefined1 local_70 [16];
  longlong local_60;
  undefined1 local_50 [32];
  undefined1 local_30 [32];
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  if (*(longlong *)(param_1 + 0x38) != 0) {
    return;
  }
  uVar4 = luaL_newstate();
  *(undefined8 *)(param_1 + 0x38) = uVar4;
  luaL_openlibs(uVar4);
  local_98 = (undefined8 ***)0x0;
  uStack_90 = 0;
  local_88 = 0;
  local_80 = 0;
  FUN_140003b50(&local_98,L"curve",5);
  FUN_140020570(&DAT_1404068f8,local_70,&local_98);
  if (*(char *)(local_60 + 0x19) == '\0') {
    puVar5 = (ushort *)(local_60 + 0x20);
    uVar2 = *(ulonglong *)(local_60 + 0x30);
    if (7 < *(ulonglong *)(local_60 + 0x38)) {
      puVar5 = *(ushort **)puVar5;
    }
    pppuVar8 = &local_98;
    if (7 < local_80) {
      pppuVar8 = local_98;
    }
    uVar7 = local_88;
    if (uVar2 < local_88) {
      uVar7 = uVar2;
    }
    if (uVar7 != 0) {
      lVar9 = (longlong)pppuVar8 - (longlong)puVar5;
      do {
        uVar1 = *(ushort *)(lVar9 + (longlong)puVar5);
        bVar10 = uVar1 < *puVar5;
        if (uVar1 != *puVar5) goto LAB_1400a2d69;
        puVar5 = puVar5 + 1;
        uVar7 = uVar7 - 1;
      } while (uVar7 != 0);
    }
    bVar10 = local_88 < uVar2;
LAB_1400a2d69:
    if (!bVar10) {
      FUN_1400034a0(local_30,local_60 + 0x60);
      FUN_140002a40(&local_98);
      FUN_1400034a0(local_70,local_30);
      puVar6 = (undefined8 *)FUN_140003a10(local_50,local_70);
      if (0xf < (ulonglong)puVar6[3]) {
        puVar6 = (undefined8 *)*puVar6;
      }
      iVar3 = luaL_loadfilex(*(undefined8 *)(param_1 + 0x38),puVar6,0);
      if (iVar3 == 0) {
        local_a0 = 0;
        local_a8 = 0;
        lua_pcallk(*(undefined8 *)(param_1 + 0x38),0,0xffffffff,0);
      }
      FUN_140003430(local_50);
      FUN_140002a40(local_30);
      return;
    }
  }
                    /* WARNING: Subroutine does not return */
  FUN_1400f0d5c("invalid map<K, T> key");
}


